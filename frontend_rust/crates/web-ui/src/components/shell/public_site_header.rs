use crate::components::icons::{ContextOsMark, Icon, IconView};
use crate::components::shell::app_context::last_app_context;
use crate::components::ui::{CosButton, CosButtonKind, CosButtonSize, CosIconButton};
use crate::i18n::{UiLocale, lookup, use_i18n};
use crate::routes::dest;
use leptos::prelude::*;
use leptos_router::hooks::use_location;

/// 存在 `/en/*` 镜像的公开内容路径（真实路由声明见 `app.rs`）。
///
/// 只有这些路径可以用「切到 /en/… 或裸路径」的方式换语言；登录、注册、
/// 找回密码、分享与 App 内页面没有英文镜像，切语言只能换界面 locale，
/// 不能生成 `/en/login` 这类不存在的 URL。
fn has_en_mirror(path: &str) -> bool {
    let zh = path.strip_prefix("/en").unwrap_or(path);
    let zh = if zh.is_empty() { "/" } else { zh };
    zh == "/" || zh == "/pricing" || ["/help", "/integrations", "/compare", "/scenarios", "/legal"]
        .iter()
        .any(|prefix| zh == *prefix || zh.strip_prefix(prefix).is_some_and(|rest| rest.starts_with('/')))
}

#[component]
pub fn PublicSiteHeader(
    #[prop(default = "zh")] locale: &'static str,
    #[prop(default = "none")] active: &'static str,
) -> impl IntoView {
    let location = use_location();
    let en = locale == "en";
    let i18n = use_i18n();
    // 镜像页沿用页面声明的 locale（SSR 首帧即正确，与 hreflang 一致）；
    // 无镜像页没有英文 URL，只能由界面 locale 决定。
    let is_en = Signal::derive(move || {
        if has_en_mirror(&location.pathname.get()) {
            en
        } else {
            i18n.locale.get() == UiLocale::En
        }
    });
    let t = move |key: &'static str| {
        lookup(if is_en.get() { UiLocale::En } else { UiLocale::ZhCn }, key)
    };
    let menu_open = RwSignal::new(false);
    // 无镜像路由不跳转：只切界面 locale，保留 path 与 query。
    let mirror = has_en_mirror(&location.pathname.get_untracked());
    let lang_zh = Signal::derive(move || {
        let path = location.pathname.get();
        if path == "/en" {
            "/".to_string()
        } else if let Some(rest) = path.strip_prefix("/en/") {
            format!("/{rest}")
        } else {
            path
        }
    });
    let lang_en = Signal::derive(move || {
        let path = location.pathname.get();
        if path == "/" || path.is_empty() {
            "/en".to_string()
        } else if path.starts_with("/en/") || path == "/en" {
            path
        } else {
            format!("/en{path}")
        }
    });
    let help_href = move || if is_en.get() { "/en/help" } else { dest::HELP };
    let pricing_href = move || if is_en.get() { "/en/pricing" } else { dest::PRICING };
    let mcp_href = move || if is_en.get() { "/en/integrations/mcp" } else { dest::MCP };
    let legal_href = move || if is_en.get() { "/en/legal" } else { dest::LEGAL };

    // 登录态右侧「← 回到 {label}」，匿名态「登录 / 进入应用」。
    let token = expect_context::<RwSignal<String>>();
    let return_ctx = Signal::derive(move || {
        if token.get().is_empty() {
            None
        } else {
            Some(last_app_context())
        }
    });

    view! {
        <header class="mkt-chrome" data-testid="marketing-chrome">
            <div class="mkt-chrome-inner">
                <a class="app-top-bar-brand" href=dest::CHAT data-testid="mkt-brand-lockup" aria-label="Context OS">
                    <ContextOsMark size=28/>
                    <span class="app-top-bar-wordmark">"Context OS"</span>
                </a>
                <CosIconButton
                    class="mkt-nav-toggle"
                    icon=Icon::Sidebar
                    icon_size=18
                    test_id="mkt-nav-toggle"
                    aria_label=move || t("marketingChrome.menu")
                    aria_expanded=Signal::derive(move || Some(menu_open.get()))
                    on_click=Callback::new(move |_| menu_open.update(|v| *v = !*v))
                />
                <nav class="mkt-chrome-nav" class:open=move || menu_open.get() aria-label=move || t("marketingChrome.navAria")>
                    <a
                        href=move || pricing_href()
                        class=if active == "pricing" { "mkt-nav-link is-active" } else { "mkt-nav-link" }
                        data-testid="mkt-nav-pricing"
                    >
                        {move || t("productChrome.pricing")}
                    </a>
                    <a
                        href=move || mcp_href()
                        class=if active == "mcp" { "mkt-nav-link is-active" } else { "mkt-nav-link" }
                        data-testid="mkt-nav-mcp"
                    >
                        {move || t("productChrome.mcp")}
                    </a>
                    <a
                        href=move || help_href()
                        class=if active == "help" { "mkt-nav-link is-active" } else { "mkt-nav-link" }
                        data-testid="mkt-nav-help"
                    >
                        {move || t("productChrome.help")}
                    </a>
                    <a
                        href=move || legal_href()
                        class=if active == "legal" { "mkt-nav-link is-active" } else { "mkt-nav-link" }
                        data-testid="mkt-nav-legal"
                    >
                        {move || t("marketingChrome.legal")}
                    </a>
                    <span class="mkt-lang" role="group" aria-label="Language">
                        <Show
                            when=move || mirror
                            fallback=move || view! {
                                <CosButton size=CosButtonSize::Sm active=Signal::derive(move || !is_en.get()) on_click=Callback::new(move |_| i18n.set_locale(UiLocale::ZhCn)) test_id="mkt-lang-zh-CN">
                                    {move || t("workspaceLanguageChinese")}
                                </CosButton>
                                <CosButton size=CosButtonSize::Sm active=is_en on_click=Callback::new(move |_| i18n.set_locale(UiLocale::En)) test_id="mkt-lang-en">
                                    "EN"
                                </CosButton>
                            }
                        >
                            <CosButton size=CosButtonSize::Sm active=Signal::derive(move || !is_en.get()) href=Signal::derive(move || lang_zh.get()) test_id="mkt-lang-zh-CN">
                                {move || t("workspaceLanguageChinese")}
                            </CosButton>
                            <CosButton size=CosButtonSize::Sm active=is_en href=Signal::derive(move || lang_en.get()) test_id="mkt-lang-en">
                                "EN"
                            </CosButton>
                        </Show>
                    </span>
                    {move || match return_ctx.get() {
                        Some(ctx) => view! {
                            <a class="mkt-nav-link mkt-return-link" data-testid="mkt-nav-return" href=ctx.path>
                                <IconView kind=Icon::ArrowLeft size=14/>
                                {t("docsHelp.returnTo")}{" "}{ctx.label}
                            </a>
                        }.into_any(),
                        None => view! {
                            <CosButton size=CosButtonSize::Sm kind=CosButtonKind::Primary href=dest::CHAT test_id="mkt-nav-enter-app">
                                {move || t("marketingChrome.enterApp")}
                            </CosButton>
                        }.into_any(),
                    }}
                </nav>
            </div>
        </header>
    }
}

#[cfg(test)]
mod tests {
    use super::has_en_mirror;

    #[test]
    fn public_content_paths_have_english_mirrors() {
        for path in [
            "/",
            "/en",
            "/pricing",
            "/en/pricing",
            "/help",
            "/help/faq",
            "/en/help/faq",
            "/integrations/mcp",
            "/en/integrations",
            "/compare/notebooklm",
            "/scenarios/pdf-qa",
            "/scenarios",
            "/legal/terms",
            "/en/legal/privacy",
        ] {
            assert!(has_en_mirror(path), "{path} should have an en mirror");
        }
    }

    #[test]
    fn auth_and_app_paths_have_no_english_mirror() {
        for path in [
            "/login",
            "/register",
            "/reset-password",
            "/reset-password/verify",
            "/chat",
            "/chat/p/abc",
            "/settings",
            "/usage",
            "/shares",
            "/shared/kb/token",
            "/invite/ws/member",
            "/admin/users",
            "/checkout",
            "/helpdesk",
        ] {
            assert!(!has_en_mirror(path), "{path} must not invent an en mirror");
        }
    }
}
