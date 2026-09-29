use super::public_site_header::PublicSiteHeader;
use leptos::prelude::*;

/// 公开页外框：全站统一页头（PublicSiteHeader）+ 内容区。
/// 邀请/共享库/404/首页等公开面共用，导航与营销页头一致。
#[component]
pub fn PublicLayout(
    #[prop(default = "")] locale: &'static str,
    children: Children,
) -> impl IntoView {
    view! {
        <div class="public-layout">
            <PublicSiteHeader locale=if locale.is_empty() { "zh" } else { locale }/>
            <div class="public-layout-content">{children()}</div>
        </div>
    }
}
