//! 帮助壳（ADR-0014）：顶栏（品牌 · 搜索 · 语言 · 返回/登录）+ 左侧帮助导航 +
//! 正文 + 右侧本页目录；<768px 导航收进抽屉。登录/匿名共用同一布局，不渲染业务左栏。

use crate::components::icons::{ContextOsMark, Icon, IconView};
use crate::components::shell::PublicFooter;
use crate::components::ui::{CosButton, CosButtonKind, CosButtonSize, CosIconButton};
use crate::components::shell::app_context::last_app_context;
use crate::docs::{self, DocEntry, DocSection, markdown::TocEntry};
use crate::i18n::{UiLocale, lookup};
use leptos::prelude::*;
use leptos_router::hooks::{use_location, use_navigate};

/// 帮助页共用的外框。`doc` 传当前文章用于语言切换的译文存在性判定；
/// 非文章页（首页/集成索引）传 None，语言链按机械规则生成。
#[component]
pub fn HelpShell(
    locale: UiLocale,
    /// 页头全局搜索；帮助首页已有页内搜索时关闭，避免同屏两个输入框。
    #[prop(default = true)] show_search: bool,
    #[prop(optional)] doc: Option<&'static DocEntry>,
    /// 文章页传入右栏目录；空则隐藏右栏。
    #[prop(default = Vec::new())] toc: Vec<TocEntry>,
    children: Children,
) -> impl IntoView {
    let t = move |key: &'static str| lookup(locale, key);
    let drawer_open = RwSignal::new(false);
    let query = RwSignal::new(String::new());
    let search_active = RwSignal::new(0usize);
    let search_ref = NodeRef::<leptos::html::Input>::new();
    let location = use_location();

    // Ctrl/Cmd+K 聚焦搜索（wasm 端全局监听；SSR 无事件）。
    let kbd_label = RwSignal::new("Ctrl K");
    #[cfg(target_arch = "wasm32")]
    {
        use leptos::ev::keydown;
        if web_sys::window()
            .and_then(|w| w.navigator().platform().ok())
            .is_some_and(|p| p.contains("Mac"))
        {
            kbd_label.set("⌘ K");
        }
        let handle = leptos::prelude::window_event_listener(keydown, move |ev| {
            if (ev.meta_key() || ev.ctrl_key()) && ev.key().eq_ignore_ascii_case("k") {
                ev.prevent_default();
                if let Some(input) = search_ref.get() {
                    let _ = input.focus();
                }
            }
        });
        on_cleanup(move || drop(handle));
    }

    let results = Memo::new(move |_| {
        let q = query.get();
        let mut hits = docs::search(locale, &q);
        hits.truncate(8);
        hits
    });
    let navigate = use_navigate();
    let on_search_key = move |ev: leptos::ev::KeyboardEvent| {
        let len = results.get_untracked().len();
        match ev.key().as_str() {
            "ArrowDown" => {
                ev.prevent_default();
                if len > 0 {
                    search_active.update(|i| *i = (*i + 1) % len);
                }
            }
            "ArrowUp" => {
                ev.prevent_default();
                if len > 0 {
                    search_active.update(|i| *i = if *i == 0 { len - 1 } else { *i - 1 });
                }
            }
            "Enter" => {
                if let Some(hit) = results.get_untracked().get(search_active.get_untracked()) {
                    ev.prevent_default();
                    query.set(String::new());
                    navigate(&hit.entry.locale_path(locale), Default::default());
                }
            }
            "Escape" => query.set(String::new()),
            _ => {}
        }
    };

    // 语言切换：文章页按译文存在性生成 en 链；其余页按路径机械规则。
    let zh_href = Signal::derive(move || {
        let path = location.pathname.get();
        if let Some(rest) = path.strip_prefix("/en/") {
            format!("/{rest}")
        } else {
            path
        }
    });
    let en_href = Signal::derive(move || {
        if doc.is_some_and(|d| d.en.is_none()) {
            return None;
        }
        let path = location.pathname.get();
        if path.starts_with("/en/") || path == "/en" {
            Some(path)
        } else {
            Some(format!("/en{path}"))
        }
    });

    let token = expect_context::<RwSignal<String>>();
    let return_ctx = Signal::derive(move || {
        if token.get().is_empty() {
            None
        } else {
            Some(last_app_context())
        }
    });

    let has_toc = !toc.is_empty();
    let toc_rail = has_toc.then(|| {
        view! {
            <aside class="help-toc" data-testid="help-toc">
                <p class="help-toc-label">{t("docsHelp.tocLabel")}</p>
                <ul>
                    {toc.into_iter().map(|entry| {
                        let indent = entry.depth == 3;
                        view! {
                            <li class=if indent { "help-toc-item help-toc-sub" } else { "help-toc-item" }>
                                <a href=format!("#{}", entry.id)>{entry.text}</a>
                            </li>
                        }
                    }).collect::<Vec<_>>()}
                </ul>
            </aside>
        }
    });

    // 页头搜索按页面决定是否渲染：帮助首页用页内搜索，避免同屏两个输入框。
    let search_block = show_search.then(|| {
        view! {
            <div class="help-search" data-testid="help-search">
                <IconView kind=Icon::Search size=14/>
                <input
                    node_ref=search_ref
                    class="help-search-input"
                    data-testid="help-search-input"
                    type="search"
                    placeholder=t("docsHelp.searchPlaceholder")
                    prop:value=move || query.get()
                    on:input=move |ev| {
                        query.set(event_target_value(&ev));
                        search_active.set(0);
                    }
                    on:keydown=on_search_key
                />
                <kbd class="help-search-kbd">{move || kbd_label.get()}</kbd>
                <Show when=move || !results.get().is_empty()>
                    <ul class="help-search-results" data-testid="help-search-results">
                        {move || results.get().into_iter().enumerate().map(|(i, hit)| {
                            let href = hit.entry.locale_path(locale);
                            let title = hit.title.clone();
                            let desc = hit.description.clone();
                            view! {
                                <li>
                                    <a
                                        class=if i == search_active.get() { "help-search-hit is-active" } else { "help-search-hit" }
                                        href=href
                                        on:click=move |_| query.set(String::new())
                                        on:mouseenter=move |_| search_active.set(i)
                                    >
                                        <strong>{title}</strong>
                                        <span>{desc}</span>
                                    </a>
                                </li>
                            }
                        }).collect::<Vec<_>>()}
                    </ul>
                </Show>
                <Show when=move || !query.get().trim().is_empty() && results.get().is_empty()>
                    <p class="help-search-empty" data-testid="help-search-empty">{t("docsHelp.searchEmpty")}</p>
                </Show>
            </div>
        }
    });

    view! {
        <div class="help-shell" data-testid="help-shell">
            <header class="help-topbar" data-testid="app-top-bar">
                <CosIconButton
                    class="help-nav-toggle"
                    icon=Icon::Sidebar
                    test_id="help-nav-toggle"
                    aria_label=move || t("docsHelp.navMenu")
                    aria_expanded=Signal::derive(move || Some(drawer_open.get()))
                    on_click=Callback::new(move |_| drawer_open.update(|v| *v = !*v))
                />
                <a class="help-brand" href=move || if locale == UiLocale::En { "/en/help".to_string() } else { "/help".to_string() }>
                    <ContextOsMark size=24/>
                    <span class="help-brand-text">{t("docsHelp.brand")}</span>
                </a>
                {search_block}
                <div class="help-top-actions">
                    // 帮助壳无营销页头；「定价」是公开商业入口，登录/匿名同可见。
                    <a class="help-login-link" data-testid="help-pricing-link"
                        href=move || if locale == UiLocale::En { "/en/pricing" } else { "/pricing" }>
                        {t("productChrome.pricing")}
                    </a>
                    <span class="mkt-lang" role="group" aria-label="Language">
                        <CosButton size=CosButtonSize::Sm href=Signal::derive(move || Some(zh_href.get()))
                            active=Signal::derive(move || locale == UiLocale::ZhCn) test_id="help-lang-zh">
                            {t("workspaceLanguageChinese")}
                        </CosButton>
                        {move || en_href.get().map(|href| view! {
                            <CosButton size=CosButtonSize::Sm href=href
                                active=Signal::derive(move || locale == UiLocale::En) test_id="help-lang-en">"EN"</CosButton>
                        })}
                    </span>
                    {move || match return_ctx.get() {
                        Some(ctx) => view! {
                            <a class="help-return-link" data-testid="help-return" href=ctx.path>
                                <IconView kind=Icon::ArrowLeft size=14/>
                                <span class="help-return-label">{t("docsHelp.returnTo")}{" "}{ctx.label}</span>
                            </a>
                        }.into_any(),
                        None => view! {
                            <a class="help-login-link" href=move || format!("/login?next={}", location.pathname.get())>
                                {t("docsHelp.signIn")}
                            </a>
                            <CosButton kind=CosButtonKind::Primary size=CosButtonSize::Sm href="/chat" test_id="help-enter-app">
                                {t("marketingChrome.enterApp")}
                            </CosButton>
                        }.into_any(),
                    }}
                </div>
            </header>
            <div class="help-body" class:has-toc=move || has_toc>
                <aside class="help-nav" data-testid="help-nav">
                    <HelpNav locale=locale on_navigate=Callback::new(move |_| drawer_open.set(false))/>
                </aside>
                <main class="help-main" data-testid="help-main">
                    {children()}
                </main>
                {toc_rail}
            </div>
            // 文档壳取代营销页头后丢掉的商业/法律链接由页脚收回：定价、充值、法律中心。
            <PublicFooter locale_override=locale/>
            <div class="help-drawer" class:open=move || drawer_open.get() data-testid="help-drawer">
                <div class="help-drawer-head">
                    <span class="help-brand-text">{t("docsHelp.navMenu")}</span>
                    <CosIconButton icon=Icon::Close aria_label=move || t("commonMenuClose")
                        on_click=Callback::new(move |_| drawer_open.set(false))/>
                </div>
                <HelpNav locale=locale on_navigate=Callback::new(move |_| drawer_open.set(false))/>
            </div>
            <div class="help-drawer-backdrop" class:open=move || drawer_open.get()
                on:click=move |_| drawer_open.set(false)></div>
        </div>
    }
}

/// 左导航：分区组 + 文章链接；当前路径高亮。导航一律 <a>，抽屉与侧栏共用。
#[component]
fn HelpNav(locale: UiLocale, on_navigate: Callback<()>) -> impl IntoView {
    let location = use_location();
    let t = move |key: &'static str| lookup(locale, key);
    view! {
        <nav class="help-nav-tree" aria-label=t("docsHelp.navAria")>
            {DocSection::ALL.iter().map(|section| {
                let docs_in_section: Vec<&'static DocEntry> = docs::DOCS.iter()
                    .filter(|d| d.section == *section)
                    .collect();
                if docs_in_section.is_empty() {
                    return view! { <></> }.into_any();
                }
                view! {
                    <section class="help-nav-group">
                        <p class="help-nav-section">{t(section.i18n_key())}</p>
                        <ul>
                            {docs_in_section.into_iter().map(|d| {
                                let href = d.locale_path(locale);
                                let title = d.nav_title(locale);
                                let active = {
                                    let path = location.pathname.get();
                                    path == href || path == d.path
                                };
                                view! {
                                    <li>
                                        <a class=if active { "help-nav-link is-active" } else { "help-nav-link" }
                                            href=href
                                            on:click=move |_| on_navigate.run(())
                                        >
                                            {title}
                                        </a>
                                    </li>
                                }
                            }).collect::<Vec<_>>()}
                        </ul>
                    </section>
                }.into_any()
            }).collect::<Vec<_>>()}
        </nav>
    }
}
