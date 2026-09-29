use crate::components::icons::{Icon, IconView};
use crate::components::shell::{AppShell, BackToContext};
use crate::i18n::use_i18n;
use leptos::prelude::*;

/// 帮助条目：整卡可点，点击任意空白处进入 href；links 为卡内保留的二级目的地。
/// 文案字段均为 i18n 键，渲染时经 use_i18n 解析。
struct HelpItem {
    test_id: &'static str,
    title: &'static str,
    desc: &'static str,
    href: &'static str,
    action: &'static str,
    links: &'static [(&'static str, &'static str)],
}

struct HelpGroup {
    id: &'static str,
    title: &'static str,
    items: &'static [HelpItem],
}

fn normalized(text: &str) -> String {
    text.to_lowercase()
}

const HELP_GROUPS: &[HelpGroup] = &[
    HelpGroup {
        id: "guides",
        title: "help.groupGuides",
        items: &[
            HelpItem {
                test_id: "help-card-write",
                title: "help.writeTitle",
                desc: "help.writeDesc",
                href: "/help/write",
                action: "help.writeAction",
                links: &[],
            },
            HelpItem {
                test_id: "help-card-faq",
                title: "help.faqTitle",
                desc: "help.faqDesc",
                href: "/help/faq",
                action: "help.faqAction",
                links: &[],
            },
            HelpItem {
                test_id: "help-card-release",
                title: "help.releaseTitle",
                desc: "help.releaseDesc",
                href: "/help/release-notes",
                action: "help.releaseAction",
                links: &[],
            },
        ],
    },
    HelpGroup {
        id: "integrations",
        title: "help.groupIntegrations",
        items: &[
            HelpItem {
                test_id: "help-card-mcp",
                title: "help.mcpTitle",
                desc: "help.mcpDesc",
                href: "/integrations/mcp",
                action: "help.mcpAction",
                links: &[],
            },
            HelpItem {
                test_id: "help-card-api-access",
                title: "help.apiAccessTitle",
                desc: "help.apiAccessDesc",
                href: "/help/api-access",
                action: "help.apiAccessAction",
                links: &[("/help/api-access/agents", "help.apiAccessAgentsLink")],
            },
            HelpItem {
                test_id: "help-card-compare",
                title: "help.compareTitle",
                desc: "help.compareDesc",
                href: "/help/compare",
                action: "help.compareAction",
                links: &[],
            },
        ],
    },
    HelpGroup {
        id: "account",
        title: "help.groupAccount",
        items: &[
            HelpItem {
                test_id: "help-card-pricing",
                title: "help.pricingTitle",
                desc: "help.pricingDesc",
                href: "/pricing",
                action: "help.pricingAction",
                links: &[("/usage", "help.usageLink")],
            },
            HelpItem {
                test_id: "help-card-project",
                title: "help.projectTitle",
                desc: "help.projectDesc",
                href: "/chat",
                action: "help.projectAction",
                links: &[("/shares", "help.sharesLink")],
            },
            HelpItem {
                test_id: "help-card-legal",
                title: "help.legalTitle",
                desc: "help.legalDesc",
                href: "/legal",
                action: "help.legalAction",
                links: &[("/legal/terms", "legalFooterTerms"), ("/legal/privacy", "legalFooterPrivacy"), ("/legal/licenses", "legalFooterLicenses")],
            },
        ],
    },
];

/// 应用内帮助中心（Help ≠ primary nav：不进主导航，仅从弱入口进入）。
/// 卡片整卡可点（标题链接 stretched-link 铺满卡面），按主题分组，顶部搜索过滤。
/// 过滤显隐依赖 components.css 的 `[hidden]{display:none}` 兜底规则（压过组容器的 display:flex）。
#[component]
pub fn HelpPage() -> impl IntoView {
    let i18n = use_i18n();
    let query = RwSignal::new(String::new());
    let item_matches = move |item: &HelpItem, q: &str| {
        q.is_empty()
            || normalized(&i18n.t(item.title)).contains(q)
            || normalized(&i18n.t(item.desc)).contains(q)
            || item.links.iter().any(|(_, label)| normalized(&i18n.t(label)).contains(q))
    };
    let has_hits = move || {
        let q = normalized(&query.get());
        HELP_GROUPS.iter().any(|g| g.items.iter().any(|item| item_matches(item, &q)))
    };
    view! {
        <AppShell title=Signal::derive(move || i18n.t("help.title"))>
        <leptos_meta::Title text=move || i18n.t("pageTitle.help")/>
        <div class="help-shell" data-testid="help-page">
            <header class="help-header">
                <BackToContext/>
                <h1 class="help-title">{move || i18n.t("help.title")}</h1>
                <div class="help-search">
                    <IconView kind=Icon::Search size=16 class="help-search-icon"/>
                    <input
                        type="search"
                        class="help-search-input"
                        data-testid="help-search-input"
                        prop:placeholder=move || i18n.t("help.searchPlaceholder")
                        aria-label=move || i18n.t("help.searchPlaceholder")
                        prop:value=move || query.get()
                        on:input=move |ev| query.set(event_target_value(&ev))
                    />
                </div>
            </header>
            <main class="help-content">
                {HELP_GROUPS.iter().map(|group| {
                    let group_hidden = move || {
                        let q = normalized(&query.get());
                        !group.items.iter().any(|item| item_matches(item, &q))
                    };
                    view! {
                        <section class="help-group" data-testid=format!("help-group-{}", group.id) hidden=group_hidden>
                            <h2 class="help-group-title">{move || i18n.t(group.title)}</h2>
                            <div class="help-group-cards">
                                {group.items.iter().map(|item| {
                                    let hidden = move || !item_matches(item, &normalized(&query.get()));
                                    view! {
                                        <section class="help-card" data-testid=item.test_id hidden=hidden>
                                            <h3 class="help-card-title">
                                                <a class="help-card-link" href=item.href>{move || i18n.t(item.title)}</a>
                                            </h3>
                                            <p class="help-card-desc">{move || i18n.t(item.desc)}</p>
                                            <div class="help-card-actions">
                                                <a class="help-card-action" href=item.href tabindex="-1" aria-hidden="true">{move || i18n.t(item.action)}<IconView kind=Icon::ArrowRight size=14/></a>
                                                {(!item.links.is_empty()).then(|| view! {
                                                    <span class="help-card-links">
                                                        {item.links.iter().map(|(href, label)| view! {
                                                            <a href=*href>{move || i18n.t(label)}</a>
                                                        }).collect::<Vec<_>>()}
                                                    </span>
                                                })}
                                            </div>
                                        </section>
                                    }
                                }).collect::<Vec<_>>()}
                            </div>
                        </section>
                    }
                }).collect::<Vec<_>>()}
                <p class="help-empty" data-testid="help-empty" hidden=move || has_hits()>{move || i18n.t("help.empty")}</p>
            </main>
        </div>
        </AppShell>
    }
}
