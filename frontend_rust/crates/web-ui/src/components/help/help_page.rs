use crate::components::icons::{Icon, IconView};
use crate::components::ui::{CosButton, CosButtonSize};
use crate::components::shell::{AppShell, BackToContext};
use leptos::prelude::*;

/// 应用内帮助中心（Help ≠ primary nav：不进主导航，仅从弱入口进入）。
/// 仅链接已挂载的规范路由，不制造孤儿目的地。
#[component]
pub fn HelpPage() -> impl IntoView {
    view! {
        <AppShell title=Signal::derive(|| "帮助中心".to_string())>
        <leptos_meta::Title text="帮助中心 · Context OS"/>
        <div class="help-shell" data-testid="help-page">
            <header class="help-header">
                <BackToContext/>
                <h1 class="help-title">"帮助中心"</h1>
            </header>
            <main class="help-content">
                <section class="help-card" data-testid="help-card-write">
                    <h2 class="help-card-title">"长文与提示词编写"</h2>
                    <p class="help-card-desc">
                        "撰写长文的分段策略、上下文投喂方式，以及让检索与回答更稳定的提示词建议。"
                    </p>
                    <CosButton size=CosButtonSize::Sm href="/help/write">"阅读指引"<IconView kind=Icon::ArrowRight size=14/></CosButton>
                </section>
                <section class="help-card" data-testid="help-card-mcp">
                    <h2 class="help-card-title">"MCP 与 Agent 接入"</h2>
                    <p class="help-card-desc">
                        "把项目通过 MCP 暴露给 Claude、Cursor 等外部 Agent：端点、鉴权与工具目录说明。"
                    </p>
                    <CosButton size=CosButtonSize::Sm href="/integrations/mcp">"打开 MCP 接入页"<IconView kind=Icon::ArrowRight size=14/></CosButton>
                </section>
                <section class="help-card" data-testid="help-card-api-access">
                    <h2 class="help-card-title">"API 接入"</h2>
                    <p class="help-card-desc">
                        "为项目创建密钥，把项目接进 Cursor / Claude 等外接 Agent（MCP）；Agent 可读文档与集成页互链。"
                    </p>
                    <CosButton size=CosButtonSize::Sm href="/help/api-access">"查看接入说明"<IconView kind=Icon::ArrowRight size=14/></CosButton>
                </section>
                <section class="help-card" data-testid="help-card-pricing">
                    <h2 class="help-card-title">"套餐与钱包充值"</h2>
                    <p class="help-card-desc">
                        "对比各套餐的能力差异与配额，使用钱包余额完成充值与订阅支付。"
                    </p>
                    <CosButton size=CosButtonSize::Sm href="/pricing">"查看套餐"<IconView kind=Icon::ArrowRight size=14/></CosButton>
                </section>
                <section class="help-card" data-testid="help-card-dashboard">
                    <h2 class="help-card-title">"项目与资料"</h2>
                    <p class="help-card-desc">
                        "创建项目、上传持久资料与笔记，并通过分享中心生成公开只读链接。"
                    </p>
                    <CosButton size=CosButtonSize::Sm href="/chat">"打开对话"<IconView kind=Icon::ArrowRight size=14/></CosButton>
                </section>
                <section class="help-card" data-testid="help-card-legal">
                    <h2 class="help-card-title">"法律与条款"</h2>
                    <p class="help-card-desc">
                        "服务条款、隐私政策与开源许可清单。"
                    </p>
                    <div class="help-card-links">
                        <a href="/legal">"全部条款"</a>
                        <a href="/legal/terms">"服务条款"</a>
                        <a href="/legal/privacy">"隐私政策"</a>
                        <a href="/legal/licenses">"开源许可"</a>
                    </div>
                </section>
            </main>
        </div>
        </AppShell>
    }
}
