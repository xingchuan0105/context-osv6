use super::pricing_page::PricingPage;
use crate::components::help::json_ld::{OrganizationJsonLd, SoftwareApplicationJsonLd};
use crate::i18n::UiLocale;
use leptos::prelude::*;
use leptos_meta::{Link, Meta, Title};

/// `/en/pricing`：英文定价页。套餐数据来自后端契约（与 zh 同一 API）。
/// chrome 由 PricingPage 内部按登录态选择（匿名 → 公开页头/页脚）。
#[component]
pub fn EnPricingPage() -> impl IntoView {
    view! {
        <Title text="Pricing"/>
        <Meta name="description" content="Context OS plan tiers: start free, upgrade to unlock more share slots."/>
        <Link rel="canonical" href="/en/pricing"/>
        <Link rel="alternate" hreflang="zh-CN" href="/pricing"/>
        <Link rel="alternate" hreflang="en" href="/en/pricing"/>
        <Link rel="alternate" hreflang="x-default" href="/pricing"/>
        <OrganizationJsonLd locale="en"/>
        <SoftwareApplicationJsonLd locale="en"/>
        <PricingPage locale_override=UiLocale::En/>
    }
}
