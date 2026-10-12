use crate::components::ui::AppDialog;
use crate::i18n::use_i18n;
use crate::routes::dest;
use leptos::prelude::*;

/// 上手指南（产品地图）弹窗：左侧主题导航 + 右侧说明与跳转。
/// 仅作导览，不是主导航入口。
#[component]
pub fn ProductGuideDialog(open: RwSignal<bool>) -> impl IntoView {
    let i18n = use_i18n();
    let topic = RwSignal::new("overview");

    let topics: &[(&str, &str)] = &[
        ("overview", "productGuide.nav.overview"),
        ("workspace", "productGuide.nav.workspace"),
        ("llm", "productGuide.nav.llm"),
        ("share", "productGuide.nav.share"),
        ("billing", "productGuide.nav.billing"),
        ("settings", "productGuide.nav.settings"),
        ("graph", "productGuide.nav.graph"),
    ];

    let on_close = Callback::new(move |_| {
        open.set(false);
        topic.set("overview");
    });

    let topic_body = move |id: &str| -> AnyView {
        match id {
            "overview" => view! {
                <h3>{i18n.t("productGuide.nav.overview")}</h3>
                <p>{i18n.t("productGuide.overview.body")}</p>
                <ol class="guide-steps">
                    <li>{i18n.t("productGuide.overview.step1")}</li>
                    <li>{i18n.t("productGuide.overview.step3")}</li>
                </ol>
            }
            .into_any(),
            "workspace" => view! {
                <h3>{i18n.t("productGuide.workspace.title")}</h3>
                <p>{i18n.t("productGuide.workspace.body")}</p>
                <a class="guide-link" href=dest::CHAT on:click=move |_| open.set(false)>
                    {i18n.t("productGuide.workspace.link")}" →"
                </a>
            }
            .into_any(),
            "llm" => view! {
                <h3>{i18n.t("productGuide.llm.title")}</h3>
                <p><strong>{i18n.t("productGuide.llm.platformTitle")}</strong></p>
                <p>{i18n.t("productGuide.llm.platformBody")}</p>
                <a class="guide-link" href=dest::PRICING on:click=move |_| open.set(false)>
                    {i18n.t("productGuide.llm.linkBilling")}" →"
                </a>
            }
            .into_any(),
            "share" => view! {
                <h3>{i18n.t("productGuide.share.title")}</h3>
                <p>{i18n.t("productGuide.share.body")}</p>
                <p>{i18n.t("productGuide.share.useCases")}</p>
                <a class="guide-link" href=dest::SHARES on:click=move |_| open.set(false)>
                    {i18n.t("productGuide.share.linkAnalytics")}" →"
                </a>
            }
            .into_any(),
            "billing" => view! {
                <h3>{i18n.t("productGuide.billing.title")}</h3>
                <p><strong>{i18n.t("productGuide.billing.memberTitle")}</strong></p>
                <p>{i18n.t("productGuide.billing.memberBody")}</p>
                <p><strong>{i18n.t("productGuide.billing.topupTitle")}</strong></p>
                <p>{i18n.t("productGuide.billing.topupBody")}</p>
                <a class="guide-link" href=dest::PRICING on:click=move |_| open.set(false)>
                    {i18n.t("productGuide.billing.linkPricing")}" →"
                </a>
            }
            .into_any(),
            "settings" => view! {
                <h3>{i18n.t("productGuide.settings.title")}</h3>
                <a class="guide-link" href=dest::SETTINGS on:click=move |_| open.set(false)>
                    {i18n.t("productGuide.settings.link")}" →"
                </a>
            }
            .into_any(),
            _ => view! {
                <h3>{i18n.t("productGuide.graph.title")}</h3>
                <p>{i18n.t("productGuide.graph.hint")}</p>
                <ul class="guide-graph">
                    <li><a href=dest::CHAT on:click=move |_| open.set(false)>{i18n.t("chat.pageTitle")}</a></li>
                    <li><a href=dest::SHARES on:click=move |_| open.set(false)>{i18n.t("accountMenu.shares")}</a></li>
                    <li><a href=dest::USAGE on:click=move |_| open.set(false)>{i18n.t("accountMenu.usage")}</a></li>
                    <li><a href=dest::MCP on:click=move |_| open.set(false)>{i18n.t("productGuide.graph.api")}</a></li>
                    <li><a href="/help/getting-started/quickstart" on:click=move |_| open.set(false)>{i18n.t("productGuide.fullHelp")}</a></li>
                </ul>
            }
            .into_any(),
        }
    };

    view! {
        <AppDialog open=Signal::derive(move || open.get()) on_close=on_close title_key="productGuide.title" test_id="product-guide-dialog" wide=true>
            <div class="guide-body" data-testid="product-guide">
                <nav class="guide-nav" aria-label=move || i18n.t("productGuide.title")>
                    {topics.iter().map(|(id, label)| {
                        let id = *id;
                        view! {
                            <button type="button"
                                class=move || if topic.get() == id { "guide-nav-item is-active" } else { "guide-nav-item" }
                                aria-current=move || (topic.get() == id).then_some("true")
                                data-testid=format!("guide-topic-{id}")
                                on:click=move |_| topic.set(id)>
                                {i18n.t(*label)}
                            </button>
                        }
                    }).collect_view()}
                </nav>
                <div class="guide-content">
                    <p class="guide-subtitle">{move || i18n.t("productGuide.subtitle")}</p>
                    {move || topic_body(&topic.get())}
                </div>
            </div>
        </AppDialog>
    }
}
