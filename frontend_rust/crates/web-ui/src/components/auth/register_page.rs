use crate::api_base::poc_api_base;
use crate::attribution;
use crate::components::auth::{
    email_looks_valid, next_query, safe_next_path, AuthEmailField, AuthPasswordField,
};
use crate::components::legal::legal_pages::{LEGAL_PRIVACY_VERSION, LEGAL_TERMS_VERSION};
use crate::components::ui::{CosButton, CosButtonKind, CosButtonSize};
use crate::i18n::{tf_now, t_now, use_i18n};
use leptos::prelude::*;
use leptos_router::hooks::{use_navigate, use_query_map};
use leptos_router::NavigateOptions;
use web_sdk::{auth_register, write_browser_auth, AuthUser, PersistedAuth};

#[component]
pub fn RegisterPage() -> impl IntoView {
    let token = expect_context::<RwSignal<String>>();
    let i18n = use_i18n();
    let navigate = use_navigate();
    let query_map = use_query_map();

    let full_name = RwSignal::new(String::new());
    let email = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let consent = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    let loading = RwSignal::new(false);
    let email_error = RwSignal::new(None::<String>);
    let password_error = RwSignal::new(None::<String>);

    // 与登录页同一判据；注册成功后回跳该站内路径，默认 /chat。
    let next_path = Signal::derive(move || query_map.with(|q| safe_next_path(q.get("next"))));

    let nav_for_effect = navigate.clone();
    Effect::new(move |_| {
        if !token.get().is_empty() {
            let target = next_path.get().unwrap_or_else(|| "/chat".to_string());
            nav_for_effect(&target, NavigateOptions::default());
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
            if pass_val.chars().count() < 8 {
                error.set(Some(t_now("authPasswordMinLengthRequired")));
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
            let target = next_path.get().unwrap_or_else(|| "/chat".to_string());
            leptos::task::spawn_local(async move {
                let base = poc_api_base();
                // 勾选同意 = 接受当前发布的两个法律版本；版本号与法律页同源。
                let request = contracts::auth::RegisterRequest {
                    email: email_val,
                    password: pass_val,
                    full_name: (!name_val.is_empty()).then_some(name_val),
                    terms_version: Some(LEGAL_TERMS_VERSION.to_string()),
                    privacy_version: Some(LEGAL_PRIVACY_VERSION.to_string()),
                    referral_code: None,
                    marketing: attribution::read_first_touch(),
                };
                match auth_register(&base, &request).await {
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
                        // 首触只服务一次注册；失败时保留，便于用户改错重试。
                        attribution::clear_first_touch();
                        token.set(payload.token);
                        navigate(&target, NavigateOptions::default());
                    }
                    Err(err) => {
                        error.set(Some(tf_now("auth.registerFailedDetail", &[("error", &crate::errors::describe_transport(&err))])));
                    }
                }
                loading.set(false);
            });
        }
    };

    let login_href =
        Signal::derive(move || format!("/login{}", next_query(next_path.get().as_deref())));

    view! {
        <leptos_meta::Title text=move || i18n.t("pageTitle.register")/>
        // 注册页同登录页：不参与索引，避免被当成与 /login 竞争的重复网页。
        <leptos_meta::Meta name="robots" content="noindex, follow"/>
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
                    <AuthEmailField
                        id="reg-email"
                        label_key="authEmailLabel"
                        test_id="register-email"
                        value=email
                        field_error=email_error
                    />
                    <AuthPasswordField
                        id="reg-password"
                        label_key="auth.passwordMinField"
                        test_id="register-password"
                        autocomplete="new-password"
                        min_length=8
                        value=password
                        field_error=password_error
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
                    <a href=move || login_href.get() class="auth-link" data-testid="goto-login">{move || i18n.t("auth.hasAccountCta")}</a>
                </footer>
            </main>
        </div>
    }
}

