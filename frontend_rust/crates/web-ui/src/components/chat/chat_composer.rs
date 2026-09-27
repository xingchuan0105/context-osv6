// Adapted from Rust/UI Input Prompt; see frontend_rust/THIRD_PARTY.md.
use crate::components::chat::speech_input::{SpeechInput, VoicePhase};
use crate::components::chat::{ModelRoleBadge, ScopeBar, TurnAttachmentTray};
use crate::components::icons::{Icon, IconView};
use crate::components::ui::{Button, ButtonVariant};
use crate::i18n::use_i18n;
use leptos::prelude::*;
use web_sdk::Capability;

/// Input presentation and DOM behavior. Conversation and upload policy stay with their owners.
#[component]
pub fn ChatComposer(
    model_role: Signal<String>,

    value: RwSignal<String>,
    streaming: Signal<bool>,
    locked: Signal<bool>,
    can_retry: Signal<bool>,
    history_loading: RwSignal<bool>,
    files_blocked: RwSignal<bool>,
    ready_count: RwSignal<usize>,
    knowledge_chat: bool,
    attachments: RwSignal<Vec<contracts::chat::TurnAttachment>>,
    epoch: Signal<u64>,
    attach_disabled: Signal<bool>,
    capabilities: RwSignal<Vec<Capability>>,
    capabilities_manual: RwSignal<bool>,
    on_submit: Callback<()>,
    on_stop: Callback<()>,
    on_retry: Callback<()>,
) -> impl IntoView {
    let i18n = use_i18n();
    let composer_ref = NodeRef::<leptos::html::Textarea>::new();
    let composer_height = RwSignal::new(72_i32);
    let composing = RwSignal::new(false);
    let input_initialized = RwSignal::new(false);
    let send_disabled = Signal::derive(move || locked.get() || value.get().trim().is_empty());
    let speech = SpeechInput::new();
    let speech_supported = SpeechInput::available();
    let focus = move || {
        if let Some(area) = composer_ref.get() {
            let _ = area.focus();
        }
    };
    let submit = move || {
        if send_disabled.get_untracked() || composing.get_untracked() {
            return;
        }
        on_submit.run(());
        focus();
    };

    // Adopt text entered into the SSR textarea before hydration; subsequent
    // programmatic edits (send, edit-message) synchronize the value and height.
    Effect::new(move |_| {
        let desired = value.get();
        #[cfg(target_arch = "wasm32")]
        if let Some(area) = composer_ref.get() {
            if !input_initialized.get_untracked() {
                input_initialized.set(true);
                let typed = area.value();
                if !typed.is_empty() && desired.is_empty() {
                    value.set(typed);
                    return;
                }
            }
            if area.value() != desired { area.set_value(&desired); }
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = (&desired, input_initialized);
        autosize_composer(composer_ref, composer_height);
    });

    view! {
        <form
            class="chat-composer"
            aria-label=move || i18n.t("chat.composerSendLabel")
            data-testid="chat-composer"
            data-knowledge=knowledge_chat
            data-ready=move || input_initialized.get().to_string()
            on:submit=move |ev| {
                ev.prevent_default();
                submit();
            }
        >
            <label class="sr-only" for="chat-composer-input">
                {move || i18n.t("chat.composerInputLabel")}
            </label>
            <textarea
                id="chat-composer-input"
                data-testid="composer-input"
                node_ref=composer_ref
                rows=2
                aria-describedby="chat-composer-hint"
                placeholder=move || i18n.t("chat.composerPlaceholder")
                on:input=move |ev| value.set(event_target_value(&ev))
                on:compositionstart=move |_| composing.set(true)
                on:compositionend=move |_| composing.set(false)
                on:keydown=move |ev| {
                    if ev.key() == "Enter" && !ev.shift_key()
                        && !ev.is_composing() && ev.key_code() != 229 && !composing.get_untracked()
                    {
                        ev.prevent_default();
                        submit();
                    }
                }
            ></textarea>
            <Show when=move || !knowledge_chat>
                <TurnAttachmentTray files=attachments files_blocked=files_blocked disabled=attach_disabled epoch=epoch/>
            </Show>
            <div class="chat-composer-footer">
                <ScopeBar
                    capabilities=capabilities capabilities_manual=capabilities_manual
                    ready_count=Signal::derive(move || ready_count.get()) disabled=locked
                    knowledge_chat=knowledge_chat
                />
                <div class="chat-composer-actions">
                    <ModelRoleBadge model_role=model_role/>
                    {speech_supported.then(|| {
                        view! {
                            <button
                                type="button"
                                class=move || match speech.phase() {
                                    VoicePhase::Recording => "cos-icon-btn is-listening",
                                    VoicePhase::Transcribing => "cos-icon-btn is-busy",
                                    VoicePhase::Idle => "cos-icon-btn",
                                }
                                data-testid="voice-input-button"
                                aria-label=move || i18n.t("chat.voiceInput")
                                aria-pressed=Signal::derive(move || (speech.phase() == VoicePhase::Recording).to_string())
                                disabled=move || streaming.get() || locked.get() || speech.phase() == VoicePhase::Transcribing
                                on:click=move |_| {
                                    let lang = if matches!(i18n.locale.get(), crate::i18n::UiLocale::En) { "en" } else { "zh" };
                                    speech.toggle(lang, value);
                                }
                            >
                                <IconView kind=Icon::Mic size=18/>
                            </button>
                        }
                    })}
                    <Show when=move || can_retry.get()>
                        <Button variant=ButtonVariant::Secondary test_id="retry-button"
                            on_click=Callback::new(move |_| { on_retry.run(()); focus(); })>
                            <span class="sr-only">{move || i18n.t("chat.retry")}</span>
                            <IconView kind=Icon::Retry size=18/>
                        </Button>
                    </Show>
                    <Show when=move || streaming.get() fallback=move || view! {
                        <Button button_type="submit" disabled=send_disabled test_id="send-button">
                            <span class="sr-only">{move || i18n.t("workspaceSend")}</span>
                            <IconView kind=Icon::Send/>
                        </Button>
                    }>
                        <Button test_id="stop-button"
                            on_click=Callback::new(move |_| { on_stop.run(()); focus(); })>
                            <span class="sr-only">{move || i18n.t("workspaceChatStop")}</span>
                            <IconView kind=Icon::Stop/>
                        </Button>
                    </Show>
                </div>
            </div>
            <Show when=move || speech.error_key().is_some()>
                <p class="chat-voice-error" role="alert" data-testid="voice-input-error">
                    {move || speech.error_key().map(|key| i18n.t(key))}
                </p>
            </Show>
            <p id="chat-composer-hint" class=move || if history_loading.get() || files_blocked.get() || streaming.get() { "chat-composer-hint" } else { "sr-only" } role="status">
                {move || i18n.t(if history_loading.get() {
                    "chat.historyLoading"
                } else if files_blocked.get() {
                    "chat.composerFilesPending"
                } else if streaming.get() {
                    "chat.composerStreaming"
                } else {
                    "chat.composerShortcut"
                })}
            </p>
        </form>
    }
}

fn autosize_composer(
    composer_ref: NodeRef<leptos::html::Textarea>,
    composer_height: RwSignal<i32>,
) {
    #[cfg(target_arch = "wasm32")]
    {
        let Some(area) = composer_ref.get() else {
            return;
        };
        let html: &web_sys::HtmlElement = &area;
        let _ = html.style().set_property("height", "auto");
        let height = if area.value().is_empty() {
            72
        } else {
            html.scroll_height().clamp(72, 240)
        };
        composer_height.set(height);
        let _ = html.style().set_property("height", &format!("{height}px"));
    }
    let _ = (composer_ref, composer_height);
}
