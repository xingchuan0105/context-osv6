//! 认证页共用外框（STYLE_BASELINE §8.2）：桌面「左说明 + 右表单」，手机只留品牌头与表单。
//! 表单本体、错误态与跳转逻辑仍由各页面持有；此组件只提供版面与品牌入口。
use crate::components::icons::ContextOsMark;
use crate::i18n::use_i18n;
use leptos::prelude::*;

#[component]
pub fn AuthShell(
    /// 表单区的可访问名称，由页面传入已本地化的标题。
    #[prop(into)] aria_label: Signal<String>,
    children: Children,
) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <div class="auth-layout">
            <aside class="auth-narrative" aria-hidden="true">
                <a class="auth-brand" href="/">
                    <ContextOsMark size=28/>
                    <span class="auth-brand-name">"Context OS"</span>
                </a>
                <p class="auth-claim">{move || i18n.t("auth.narrativeClaim")}</p>
                <p class="auth-lede">{move || i18n.t("auth.narrativeLede")}</p>
                <ul class="auth-points">
                    <li>{move || i18n.t("auth.narrativePointChat")}</li>
                    <li>{move || i18n.t("auth.narrativePointAccess")}</li>
                    <li>{move || i18n.t("auth.narrativePointShare")}</li>
                </ul>
            </aside>
            <main class="auth-card" aria-label=aria_label>
                <a class="auth-brand auth-brand--mobile" href="/">
                    <ContextOsMark size=24/>
                    <span class="auth-brand-name">"Context OS"</span>
                </a>
                {children()}
            </main>
        </div>
    }
}
