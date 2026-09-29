use super::app_context;
use leptos::prelude::*;

/// FocusShell：全屏专注页（定价/收银台/充值/付费墙）——无 rail 无应用页头。
/// 登录态左上角给「← 回到 {最近上下文}」；匿名态调用方自行处理入口。
#[component]
pub fn FocusShell(children: Children) -> impl IntoView {
    // 返回链无条件渲染：SSR 依据 cookie 判登录，与客户端水合初值不一致会造成
    // hydration mismatch；专注页本身只服务登录态流程，匿名访问会被页面重定向。
    let target = RwSignal::new(app_context::default_context());
    Effect::new(move |_| target.set(app_context::last_app_context()));
    view! {
        <div class="focus-shell">
            <a class="app-back-context focus-shell-back" data-testid="focus-back"
                href=move || target.get().path>
                {move || crate::i18n::t_now("nav.backToContext").replace("{label}", &target.get().label)}
            </a>
            <div class="focus-shell-content">{children()}</div>
        </div>
    }
}
