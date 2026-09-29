use crate::api_base::poc_api_base;
use crate::components::auth::{email_looks_valid, AuthPasswordField};
use crate::components::ui::{CosButton, CosButtonKind, CosButtonSize};
use crate::i18n::{tf_now, t_now, use_i18n};
use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use leptos_router::NavigateOptions;
use web_sdk::{auth_register, write_browser_auth, AuthUser, PersistedAuth};

#[component]
pub fn RegisterPage() -> impl IntoView {
    let token = expect_context::<RwSignal<String>>();
    let i18n = use_i18n();
    let navigate = use_navigate();

    let full_name = RwSignal::new(String::new());
    let email = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let consent = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    let loading = RwSignal::new(false);
    let email_error = RwSignal::new(None::<String>);
    let password_error = RwSignal::new(None::<String>);

    let nav_for_effect = navigate.clone();
    Effect::new(move |_| {
        if !token.get().is_empty() {
            nav_for_effect("/chat", NavigateOptions::default());
        }
    });

    let on_submit = {
        let navigate = navigate.clone();
        move |ev: leptos::ev::SubmitEvent| {
            ev.prevent_default();
            let email_val = email.get().trim().to_string();
            let pass_val = password.get();
            let name_val = full_name.get().trim().to_string();

            if email_val.is_empty() || pass_val.is_empty() {
                error.set(Some(t_now("auth.registerNeedFields")));
                return;
            }
            if !email_looks_valid(&email_val) {
                email_error.set(Some(t_now("auth.emailInvalid")));
                error.set(Some(t_now("auth.registerNeedFields")));
                return;
            }
            if pass_val.len() < 8 {
                error.set(Some(t_now("auth.resetNeedPassword")));
                return;
            }
            if !consent.get() {
                error.set(Some(t_now("authErrorConsentRequired")));
                return;
            }
            if loading.get() {
                return;
            }

            loading.set(true);
            error.set(None);

            let navigate = navigate.clone();
            leptos::task::spawn_local(async move {
                let base = poc_api_base();
                let name_opt = (!name_val.is_empty()).then_some(name_val.as_str());
                match auth_register(&base, &email_val, &pass_val, name_opt).await {
                    Ok(payload) => {
                        let auth = PersistedAuth {
                            token: payload.token.clone(),
                            user: AuthUser {
                                id: payload.user.id,
                                email: payload.user.email,
                                full_name: payload.user.full_name,
                                bio: payload.user.bio,
                                contact_url: payload.user.contact_url,
                                avatar_url: payload.user.avatar_url,
                                banner_url: payload.user.banner_url,
                                public_profile_enabled: Some(payload.user.public_profile_enabled),
                            },
                        };
                        write_browser_auth(&auth);
                        token.set(payload.token);
                        navigate("/chat", NavigateOptions::default());
                    }
                    Err(err) => {
                        error.set(Some(tf_now("auth.registerFailedDetail", &[("error", &err.to_string())])));
                    }
                }
                loading.set(false);
            });
        }
    };

    view! {
        <leptos_meta::Title text=move || i18n.t("pageTitle.register")/>
        <div class="auth-page-container">
            <main class="auth-card" aria-label=move || i18n.t("auth.registerAria")>
                <header class="auth-header">
                    <h1 class="auth-title">{move || i18n.t("auth.registerHeading")}</h1>
                    <p class="auth-subtitle">{move || i18n.t("auth.registerLead")}</p>
                </header>
                <form class="auth-form" on:submit=on_submit>
                    <div class="auth-field">
                        <label for="reg-name">
                            {move || i18n.t("auth.nameNickname")}
                            <span class="auth-optional">{move || i18n.t("authOptional")}</span>
                        </label>
                        <input
                            id="reg-name"
                            type="text"
                            data-testid="register-name"
                            placeholder=move || i18n.t("auth.namePlaceholder")
                            prop:value=move || full_name.get()
                            on:input=move |ev| full_name.set(event_target_value(&ev))
                        />
                    </div>
                    <div class="auth-field">
                        <label for="reg-email">{move || i18n.t("authEmailLabel")}</label>
                        <input
                            id="reg-email"
                            type="email"
                            data-testid="register-email"
                            placeholder="you@example.com"
                            aria-invalid=move || email_error.get().is_some().to_string()
                            aria-describedby="reg-email-error"
                            prop:value=move || email.get()
                            on:input=move |ev| {
                                email.set(event_target_value(&ev));
                                email_error.set(None);
                            }
                            on:blur=move |_| {
                                let v = email.get_untracked().trim().to_string();
                                email_error.set((!v.is_empty() && !email_looks_valid(&v)).then(|| t_now("auth.emailInvalid")));
                            }
                            required
                        />
                        {move || {
                            email_error.get().map(|msg| {
                                view! { <p class="auth-field-error" id="reg-email-error" role="alert" data-testid="register-email-error">{msg}</p> }
                            })
                        }}
                    </div>
                    <AuthPasswordField
                        id="reg-password"
                        label_key="auth.passwordMinField"
                        test_id="register-password"
                        autocomplete="new-password"
                        value=password
                        field_error=password_error
                        on_blur=Callback::new(move |_| {
                            let v = password.get_untracked();
                            password_error.set((!v.is_empty() && v.len() < 8).then(|| t_now("authPasswordMinLengthRequired")));
                        })
                    />
                    <div class="auth-field-checkbox">
                        <label>
                            <input
                                type="checkbox"
                                data-testid="consent-checkbox"
                                aria-label=move || i18n.t("auth.consentAriaLabel")
                                prop:checked=move || consent.get()
                                on:change=move |ev| consent.set(event_target_checked(&ev))
                            />
                            {move || i18n.t("auth.consentPrefix")}
                            <a href="/legal/terms" target="_blank" rel="noreferrer">{move || i18n.t("productChrome.terms")}</a>
                            {move || i18n.t("auth.consentAnd")}
                            <a href="/legal/privacy" target="_blank" rel="noreferrer">{move || i18n.t("productChrome.privacy")}</a>
                        </label>
                    </div>
                    {move || {
                        error.get().map(|msg| {
                            view! {
                                <p class="auth-error" role="alert" data-testid="register-error">
                                    {msg}
                                </p>
                            }
                        })
                    }}
                    <CosButton kind=CosButtonKind::Primary size=CosButtonSize::Lg block=true button_type="submit" test_id="register-submit" disabled=move || loading.get()>
                        {move || if loading.get() { i18n.t("authCreatingAccount") } else { i18n.t("auth.registerSubmit") }}
                    </CosButton>
                </form>
                <footer class="auth-footer-links">
                    <a href="/login" class="auth-link" data-testid="goto-login">{move || i18n.t("auth.hasAccountCta")}</a>
                </footer>
            </main>
        </div>
    }
}
