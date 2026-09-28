use crate::api_base::poc_api_base;
use crate::components::icons::Icon;
use crate::components::ui::{CosButton, CosButtonSize};
use crate::i18n::{t_now, use_i18n};
use leptos::prelude::*;
use web_sdk::BrowserRestClient;
use contracts::chat::MessageFeedbackRating;

#[component]
pub fn MessageActions(
    content: String,
    session_id: Option<String>,
    message_id: Option<i64>,
    /// 仅在最后一条助手消息上由调用方传入：沿用 composer 的 retry 链路重发上一轮。
    #[prop(optional)]
    on_regenerate: Option<Callback<()>>,
    #[prop(optional)]
    regenerate_visible: Option<Signal<bool>>,
    #[prop(optional)]
    regenerate_enabled: Option<Signal<bool>>,
) -> impl IntoView {
    let token = expect_context::<RwSignal<String>>();
    let copied = RwSignal::new(false);
    let rating = RwSignal::new(None::<&'static str>);
    let feedback_error = RwSignal::new(None::<String>);
    let busy = RwSignal::new(false);

    let i18n = use_i18n();
    let copy_content = content.clone();
    let on_copy = move |_| {
        copy_to_clipboard(copy_content.clone());
        copied.set(true);
        leptos::task::spawn_local(async move {
            sleep_ms(2000).await;
            copied.set(false);
        });
    };

    let sid_for_actions = session_id.clone();
    let has_ids = session_id.is_some() && message_id.is_some();

    view! {
        <div class="chat-message-actions" data-testid="message-actions">
            <CosButton icon=Signal::derive(move || if copied.get() { Icon::Check } else { Icon::Copy }) size=CosButtonSize::Sm test_id="copy-answer-button" aria_label=move || i18n.t(if copied.get() { "workspaceChatCodeCopied" } else { "chat.copyAnswer" }) on_click=Callback::new(on_copy)>
                {move || {
                    if copied.get() {
                        i18n.t("workspaceChatCodeCopied")
                    } else {
                        i18n.t("workspaceChatActionCopy")
                    }
                }}
            </CosButton>
            {has_ids.then(move || {
                let sid_up = sid_for_actions.clone();
                let sid_down = sid_for_actions.clone();
                view! {
                    <CosButton
                        icon=Icon::ThumbUp
                        size=CosButtonSize::Sm
                            active=move || rating.get() == Some("up") pressed=Signal::derive(move || rating.get() == Some("up"))
                                test_id="feedback-up"
                            aria_label=move || i18n.t("chat.feedbackUp")
                        disabled=move || busy.get()
                        on_click=Callback::new(move |_| {
                            trigger_feedback(
                                sid_up.clone(),
                                message_id,
                                MessageFeedbackRating::Up,
                                token,
                                busy,
                                rating,
                                feedback_error,
                            )
                        })
                    >
                        {move || i18n.t("chat.feedbackUpShort")}
                    </CosButton>
                    <CosButton
                        icon=Icon::ThumbDown
                        size=CosButtonSize::Sm
                            active=move || rating.get() == Some("down") pressed=Signal::derive(move || rating.get() == Some("down"))
                                test_id="feedback-down"
                            aria_label=move || i18n.t("chat.feedbackDown")
                        disabled=move || busy.get()
                        on_click=Callback::new(move |_| {
                            trigger_feedback(
                                sid_down.clone(),
                                message_id,
                                MessageFeedbackRating::Down,
                                token,
                                busy,
                                rating,
                                feedback_error,
                            )
                        })
                    >
                        {move || i18n.t("chat.feedbackDownShort")}
                    </CosButton>
                }
            })}
            {on_regenerate.map(|regenerate| {
                view! {
                    <CosButton icon=Icon::Retry size=CosButtonSize::Sm test_id="regenerate-answer-button" aria_label=move || i18n.t("chat.regenerateAnswer") hidden=move || regenerate_visible.is_some_and(|visible| !visible.get()) disabled=move || regenerate_enabled.is_some_and(|enabled| !enabled.get()) on_click=Callback::new(move |_| regenerate.run(()))>
                        {move || i18n.t("chat.regenerateAnswer")}
                    </CosButton>
                }
            })}
            {move || {
                feedback_error.get().map(|err| {
                    view! {
                        <span class="chat-feedback-error" role="alert" data-testid="feedback-error">
                            {err}
                        </span>
                    }
                })
            }}
        </div>
    }
}

fn trigger_feedback(
    session_id: Option<String>,
    message_id: Option<i64>,
    new_rating: MessageFeedbackRating,
    token: RwSignal<String>,
    busy: RwSignal<bool>,
    rating: RwSignal<Option<&'static str>>,
    feedback_error: RwSignal<Option<String>>,
) {
    if busy.get() {
        return;
    }
    let Some(sid) = session_id else {
        return;
    };
    let Some(mid) = message_id else {
        return;
    };
    let token_val = token.get_untracked();
    if token_val.is_empty() {
        return;
    }

    busy.set(true);
    feedback_error.set(None);
    leptos::task::spawn_local(async move {
        let client = BrowserRestClient::new(&poc_api_base(), Some(token_val));
        match client.submit_feedback(&sid, mid, new_rating).await {
            Ok(_) => {
                rating.set(Some(match new_rating {
                MessageFeedbackRating::Up => "up",
                MessageFeedbackRating::Down => "down",
            }));
                feedback_error.set(None);
            }
            Err(_) => {
                feedback_error.set(Some(t_now("chat.feedbackFailed")));
            }
        }
        busy.set(false);
    });
}

#[cfg(target_arch = "wasm32")]
fn copy_to_clipboard(text: String) {
    if let Some(window) = web_sys::window() {
        let promise = window.navigator().clipboard().write_text(&text);
        wasm_bindgen_futures::spawn_local(async move {
            let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
        });
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn copy_to_clipboard(_text: String) {}

#[cfg(target_arch = "wasm32")]
async fn sleep_ms(ms: i32) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms);
    });
    let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
}

#[cfg(not(target_arch = "wasm32"))]
async fn sleep_ms(_ms: i32) {}
