use crate::components::icons::{Icon, IconView};
use crate::components::shell::{AppShell, BackToContext};
use leptos::prelude::*;

/// 帮助条目：整卡可点，点击任意空白处进入 href；links 为卡内保留的二级目的地。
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

fn item_matches(item: &HelpItem, q: &str) -> bool {
    q.is_empty()
        || normalized(item.title).contains(q)
        || normalized(item.desc).contains(q)
        || item.links.iter().any(|(_, label)| normalized(label).contains(q))
}

const HELP_GROUPS: &[HelpGroup] = &[
    HelpGroup {
        id: "guides",
        title: "使用指南",
        items: &[
            HelpItem {
                test_id: "help-card-write",
                title: "长文与提示词编写",
                desc: "撰写长文的分段策略、上下文投喂方式，以及让检索与回答更稳定的提示词建议。",
                href: "/help/write",
                action: "阅读指引",
                links: &[],
            },
            HelpItem {
                test_id: "help-card-faq",
                title: "常见问题",
                desc: "账号、项目、资料与分享的常见问题汇总。",
                href: "/help/faq",
                action: "查看 FAQ",
                links: &[],
            },
            HelpItem {
                test_id: "help-card-release",
                title: "更新日志",
                desc: "各版本的功能变化与修复记录。",
                href: "/help/release-notes",
                action: "查看更新",
                links: &[],
            },
        ],
    },
    HelpGroup {
        id: "integrations",
        title: "接入与集成",
        items: &[
            HelpItem {
                test_id: "help-card-mcp",
                title: "MCP 与 Agent 接入",
                desc: "把项目通过 MCP 暴露给 Claude、Cursor 等外部 Agent：端点、鉴权与工具目录说明。",
                href: "/integrations/mcp",
                action: "打开 MCP 接入页",
                links: &[],
            },
            HelpItem {
                test_id: "help-card-api-access",
                title: "API 接入",
                desc: "为项目创建密钥，把项目接进 Cursor / Claude 等外接 Agent（MCP）；Agent 可读文档与集成页互链。",
                href: "/help/api-access",
                action: "查看接入说明",
                links: &[("/help/api-access/agents", "Agent 调用示例")],
            },
            HelpItem {
                test_id: "help-card-compare",
                title: "能力对比",
                desc: "Context OS 与常见文档问答、知识库方案的能力对比。",
                href: "/help/compare",
                action: "查看对比",
                links: &[],
            },
        ],
    },
    HelpGroup {
        id: "account",
        title: "账户与条款",
        items: &[
            HelpItem {
                test_id: "help-card-pricing",
                title: "套餐与钱包充值",
                desc: "对比各套餐的能力差异与配额，使用钱包余额完成充值与订阅支付。",
                href: "/pricing",
                action: "查看套餐",
                links: &[("/usage", "用量与充值")],
            },
            HelpItem {
                test_id: "help-card-dashboard",
                title: "项目与资料",
                desc: "创建项目、上传持久资料与笔记，并通过分享中心生成公开只读链接。",
                href: "/chat",
                action: "打开对话",
                links: &[("/shares", "分享管理")],
            },
            HelpItem {
                test_id: "help-card-legal",
                title: "法律与条款",
                desc: "服务条款、隐私政策与开源许可清单。",
                href: "/legal",
                action: "全部条款",
                links: &[("/legal/terms", "服务条款"), ("/legal/privacy", "隐私政策"), ("/legal/licenses", "开源许可")],
            },
        ],
    },
];

/// 应用内帮助中心（Help ≠ primary nav：不进主导航，仅从弱入口进入）。
/// 卡片整卡可点（标题链接 stretched-link 铺满卡面），按主题分组，顶部搜索过滤。
#[component]
pub fn HelpPage() -> impl IntoView {
    let query = RwSignal::new(String::new());
    let has_hits = move || {
        let q = normalized(&query.get());
        HELP_GROUPS.iter().any(|g| g.items.iter().any(|item| item_matches(item, &q)))
    };
    view! {
        <AppShell title=Signal::derive(|| "帮助中心".to_string())>
        <leptos_meta::Title text="帮助中心 · Context OS"/>
        <div class="help-shell" data-testid="help-page">
            <header class="help-header">
                <BackToContext/>
                <h1 class="help-title">"帮助中心"</h1>
                <div class="help-search">
                    <IconView kind=Icon::Search size=16 class="help-search-icon"/>
                    <input
                        type="search"
                        class="help-search-input"
                        data-testid="help-search-input"
                        placeholder="搜索帮助主题"
                        aria-label="搜索帮助主题"
                        prop:value=move || query.get()
                        on:input=move |ev| query.set(event_target_value(&ev))
                    />
                </div>
            </header>
            <main class="help-content">
                {HELP_GROUPS.iter().map(|group| {
                    view! {
                        <section class="help-group" data-testid=format!("help-group-{}", group.id)>
                            <h2 class="help-group-title">{group.title}</h2>
                            <div class="help-group-cards">
                                {group.items.iter().map(|item| {
                                    let hidden = move || !item_matches(item, &normalized(&query.get()));
                                    view! {
                                        <section class="help-card" data-testid=item.test_id hidden=hidden>
                                            <h3 class="help-card-title">
                                                <a class="help-card-link" href=item.href>{item.title}</a>
                                            </h3>
                                            <p class="help-card-desc">{item.desc}</p>
                                            <div class="help-card-actions">
                                                <a class="help-card-action" href=item.href tabindex="-1" aria-hidden="true">{item.action}<IconView kind=Icon::ArrowRight size=14/></a>
                                                {(!item.links.is_empty()).then(|| view! {
                                                    <span class="help-card-links">
                                                        {item.links.iter().map(|(href, label)| view! {
                                                            <a href=*href>{*label}</a>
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
                <p class="help-empty" data-testid="help-empty" hidden=move || has_hits()>"没有匹配的帮助主题"</p>
            </main>
        </div>
        </AppShell>
    }
}
