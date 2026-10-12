use crate::api_base::poc_api_base;
use crate::components::ui::{AppDialog, CosButton, CosButtonKind};
use crate::i18n::use_i18n;
use leptos::prelude::*;
use web_sdk::BrowserRestClient;

/// D-FB feedback dialog: kind + message, submitted to `POST /api/v1/feedback`.
#[component]
pub fn FeedbackDialog(
    open: RwSignal<bool>,
    /// 帮助文档页传 `docs`，其余入口走 `general`。
    #[prop(default = "general")]
    default_kind: &'static str,
) -> impl IntoView {
    let i18n = use_i18n();
    let token = expect_context::<RwSignal<String>>();
    let kind = RwSignal::new(default_kind.to_string());
    let message = RwSignal::new(String::new());
    let sending = RwSignal::new(false);
    let sent = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);

    let on_close = Callback::new(move |_| {
        open.set(false);
        sent.set(false);
        error.set(None);
    });

    let submit = move |_| {
        if sending.get_untracked() || message.get_untracked().trim().is_empty() {
            return;
        }
        sending.set(true);
        error.set(None);
        let tok = token.get_untracked();
        let kind_value = kind.get_untracked();
        let text = message.get_untracked();
        let locale_value = i18n.locale.get_untracked().as_str().to_string();
        leptos::task::spawn_local(async move {
            let client = BrowserRestClient::new(&poc_api_base(), Some(tok));
            let page = current_page_url();
            match client
                .submit_user_feedback(&kind_value, &text, Some(&page), Some(&locale_value), None)
                .await
            {
                Ok(_) => {
                    sent.set(true);
                    message.set(String::new());
                }
                Err(err) => error.set(Some(crate::errors::describe_transport(&err))),
            }
            sending.set(false);
        });
    };

    view! {
        <AppDialog
            open=Signal::from(open)
            title_key="feedback.title"
            test_id="feedback-dialog"
            on_close=on_close
        >
            <div class="feedback-form" data-testid="feedback-form">
                <label class="feedback-field">
                    <span class="feedback-label">{move || i18n.t("feedback.kindLabel")}</span>
                    <select
                        class="share-select"
                        data-testid="feedback-kind"
                        prop:value=move || kind.get()
                        on:change=move |event: leptos::ev::Event| {
                            kind.set(event_target_value(&event));
                        }
                    >
                        <option value="general">{move || i18n.t("feedback.kind.general")}</option>
                        <option value="bug">{move || i18n.t("feedback.kind.bug")}</option>
                        <Show when=move || default_kind == "docs">
                            <option value="docs">{move || i18n.t("feedback.kind.docs")}</option>
                        </Show>
                    </select>
                </label>
                <label class="feedback-field">
                    <span class="feedback-label">{move || i18n.t("feedback.messageLabel")}</span>
                    <textarea
                        class="feedback-textarea"
                        rows="6"
                        data-testid="feedback-message"
                        placeholder=move || i18n.t("feedback.messagePlaceholder")
                        prop:value=move || message.get()
                        on:input=move |event: leptos::ev::Event| {
                            message.set(event_target_value(&event));
                        }
                    ></textarea>
                </label>
                <Show when=move || error.get().is_some()>
                    <p class="share-error" role="alert" data-testid="feedback-error">
                        {move || error.get().unwrap_or_default()}
                    </p>
                </Show>
                <Show when=move || sent.get()>
                    <p class="feedback-sent" role="status" data-testid="feedback-sent">
                        {move || i18n.t("feedback.sent")}
                    </p>
                </Show>
                <div class="feedback-actions">
                    <CosButton
                        kind=CosButtonKind::Primary
                        test_id="feedback-submit"
                        on_click=Callback::new(submit)
                        disabled=Signal::derive(move || {
                            sending.get() || message.get().trim().is_empty()
                        })
                    >
                        {move || {
                            if sending.get() {
                                i18n.t("feedback.sending")
                            } else {
                                i18n.t("feedback.submit")
                            }
                        }}
                    </CosButton>
                </div>
            </div>
        </AppDialog>
    }
}

#[cfg(target_arch = "wasm32")]
fn current_page_url() -> String {
    web_sys::window()
        .and_then(|window| window.location().href().ok())
        .unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
fn current_page_url() -> String {
    String::new()
}
