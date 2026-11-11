//! cos-btn 按钮系统构件层：variant×size 正交轴（shadcn 模型），
//! href→<a> / on_click→<button> 语义分流，icon-only 强制 aria-label。
//! 规格与视觉见 assets/style/components.css「cos-btn」区块。
use crate::components::icons::{Icon, IconView};
use leptos::prelude::*;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum CosButtonKind {
    #[default]
    Default,
    Primary,
    Danger,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum CosButtonSize {
    #[default]
    Md,
    Sm,
    Lg,
}

fn modifier_class(base: &str, kind: CosButtonKind, size: CosButtonSize, extra: &str) -> String {
    let mut c = String::from(base);
    let suffix = |name: &str| format!(" {base}--{name}");
    match kind {
        CosButtonKind::Primary => c.push_str(&suffix("primary")),
        CosButtonKind::Danger => c.push_str(&suffix("danger")),
        CosButtonKind::Default => {}
    }
    match size {
        CosButtonSize::Sm => c.push_str(&suffix("sm")),
        CosButtonSize::Lg => c.push_str(&suffix("lg")),
        CosButtonSize::Md => {}
    }
    if !extra.is_empty() {
        c.push(' ');
        c.push_str(extra);
    }
    c
}

fn or_empty(v: String) -> Option<String> {
    (!v.is_empty()).then_some(v)
}

/// 文字/图文按钮。传 `href` 渲染 <a>（导航语义），否则 <button>（动作语义）。
/// href 变体同样支持 on_click（导航前副作用，如关菜单）；disabled/loading 的链接
/// 输出 aria-disabled 并拦截跳转。
#[component]
pub fn CosButton(
    #[prop(optional)] kind: CosButtonKind,
    #[prop(optional)] size: CosButtonSize,
    #[prop(optional, into)] icon: MaybeProp<Icon>,
    #[prop(optional, into)] href: MaybeProp<String>,
    #[prop(optional)] on_click: Option<Callback<()>>,
    #[prop(default = "button")] button_type: &'static str,
    /// 切换钮语义（APG aria-pressed）。
    #[prop(optional, into)] pressed: MaybeProp<bool>,
    #[prop(default = Signal::derive(|| false), into)] disabled: Signal<bool>,
    /// 按下/选中态（输出 is-active 语义类）。
    #[prop(default = Signal::derive(|| false), into)] active: Signal<bool>,
    /// 加载态：定宽 spinner + 禁用，宽度不换行。
    #[prop(default = Signal::derive(|| false), into)] loading: Signal<bool>,
    /// 占满容器宽度。
    #[prop(optional)] block: bool,
    #[prop(optional)] id: Option<&'static str>,
    #[prop(optional, into)] test_id: MaybeProp<String>,
    #[prop(default = Signal::derive(|| String::new()), into)] aria_label: Signal<String>,
    #[prop(default = Signal::derive(|| String::new()), into)] title: Signal<String>,
    #[prop(optional, into)] aria_expanded: MaybeProp<bool>,
    #[prop(default = Signal::derive(|| String::new()), into)] aria_controls: Signal<String>,
    #[prop(default = Signal::derive(|| false), into)] hidden: Signal<bool>,
    /// <a> 下载文件名（仅 href 变体生效）。
    #[prop(optional, into)] download: MaybeProp<String>,
    /// <a> 变体：target / rel（新窗口打开时须带 noopener）。
    #[prop(optional, into)] target: MaybeProp<String>,
    #[prop(optional, into)] rel: MaybeProp<String>,
    /// 附加语义类（场景钩子/状态类，可响应式）。
    #[prop(default = Signal::derive(|| String::new()), into)] class: Signal<String>,
    children: Children,
) -> impl IntoView {
    let cls = move || {
        let mut c = modifier_class("cos-btn", kind, size, &class.get());
        if block {
            c.push_str(" cos-btn--block");
        }
        if active.get() {
            c.push_str(" is-active");
        }
        if loading.get() {
            c.push_str(" is-loading");
        }
        c
    };
    let spinner = view! {
        <Show when=move || loading.get()><span class="cos-btn-spinner" aria-hidden="true"></span></Show>
    };
    let icon_view = move || icon.get().map(|k| view! { <IconView kind=k size=16/> });
    let children_view = children();
    if href.get_untracked().is_some() {
        view! {
            <a
                id=id
                class=cls
                href=Signal::derive(move || href.get())
                data-testid=move || test_id.get()
                aria-label=move || or_empty(aria_label.get())
                title=move || or_empty(title.get())
                aria-expanded=move || aria_expanded.get().map(|v| v.to_string())
                aria-controls=move || or_empty(aria_controls.get())
                aria-disabled=move || (disabled.get() || loading.get()).then_some("true")
                tabindex=move || (disabled.get() || loading.get()).then_some(-1)
                hidden=move || hidden.get()
                download=move || download.get()
                target=move || target.get()
                rel=move || rel.get()
                on:click=move |ev| {
                    if disabled.get_untracked() || loading.get_untracked() {
                        ev.prevent_default();
                    } else if let Some(cb) = on_click {
                        cb.run(());
                    }
                }
            >
                {spinner}{icon_view()}{children_view}
            </a>
        }
        .into_any()
    } else {
        view! {
            <button
                id=id
                type=button_type
                class=cls
                disabled=move || disabled.get() || loading.get()
                data-testid=move || test_id.get()
                aria-label=move || or_empty(aria_label.get())
                title=move || or_empty(title.get())
                aria-expanded=move || aria_expanded.get().map(|v| v.to_string())
                aria-controls=move || or_empty(aria_controls.get())
                aria-pressed=move || pressed.get().map(|v| v.to_string())
                hidden=move || hidden.get()
                on:click=move |_| {
                    if !disabled.get_untracked() && !loading.get_untracked() {
                        if let Some(cb) = on_click {
                            cb.run(());
                        }
                    }
                }
            >
                {spinner}{icon_view()}{children_view}
            </button>
        }
        .into_any()
    }
}

/// 图标按钮。`aria_label` 必填——无可见文字的按钮必须可命名；同名回填 `title` tooltip。
#[component]
pub fn CosIconButton(
    /// 静态 Icon 或态驱动图标（如展开 chevron）。
    #[prop(into)] icon: Signal<Icon>,
    #[prop(into)] aria_label: Signal<String>,
    #[prop(optional)] kind: CosButtonKind,
    #[prop(optional)] size: CosButtonSize,
    #[prop(default = 16)] icon_size: u16,
    #[prop(default = "button")] button_type: &'static str,
    #[prop(optional, into)] href: MaybeProp<String>,
    #[prop(optional)] on_click: Option<Callback<()>>,
    #[prop(default = Signal::derive(|| false), into)] disabled: Signal<bool>,
    #[prop(optional, into)] pressed: MaybeProp<bool>,
    #[prop(default = Signal::derive(|| false), into)] loading: Signal<bool>,
    /// 选中态（is-active 语义类）。
    #[prop(default = Signal::derive(|| false), into)] active: Signal<bool>,
    #[prop(optional)] id: Option<&'static str>,
    #[prop(optional, into)] test_id: MaybeProp<String>,
    #[prop(optional, into)] aria_expanded: MaybeProp<bool>,
    #[prop(default = Signal::derive(|| String::new()), into)] aria_controls: Signal<String>,
    /// tooltip；缺省回填 aria_label。
    #[prop(default = Signal::derive(|| String::new()), into)] title: Signal<String>,
    /// 附加语义类（场景钩子/状态类，可响应式）。
    #[prop(default = Signal::derive(|| String::new()), into)] class: Signal<String>,
) -> impl IntoView {
    let cls = move || {
        let mut c = modifier_class("cos-icon-btn", kind, size, &class.get());
        if active.get() {
            c.push_str(" is-active");
        }
        c
    };
    let tip = move || {
        let v = title.get();
        Some(if v.is_empty() { aria_label.get() } else { v })
    };
    let inner = move || {
        if loading.get() {
            view! { <span class="cos-btn-spinner" aria-hidden="true"></span> }.into_any()
        } else {
            view! { <IconView kind=icon.get() size=icon_size/> }.into_any()
        }
    };
    if href.get_untracked().is_some() {
        view! {
            <a
                id=id
                class=cls
                href=Signal::derive(move || href.get())
                data-testid=move || test_id.get()
                aria-label=move || or_empty(aria_label.get())
                title=tip
                aria-pressed=move || pressed.get().map(|v| v.to_string())
                aria-expanded=move || aria_expanded.get().map(|v| v.to_string())
                aria-controls=move || or_empty(aria_controls.get())
                aria-disabled=move || (disabled.get() || loading.get()).then_some("true")
                on:click=move |ev| {
                    if disabled.get_untracked() || loading.get_untracked() {
                        ev.prevent_default();
                    } else if let Some(cb) = on_click {
                        cb.run(());
                    }
                }
            >
                {inner}
                <span class="sr-only">{move || aria_label.get()}</span>
            </a>
        }
        .into_any()
    } else {
        view! {
            <button
                id=id
                type=button_type
                class=cls
                disabled=move || disabled.get() || loading.get()
                data-testid=move || test_id.get()
                aria-label=move || or_empty(aria_label.get())
                title=tip
                aria-pressed=move || pressed.get().map(|v| v.to_string())
                aria-expanded=move || aria_expanded.get().map(|v| v.to_string())
                aria-controls=move || or_empty(aria_controls.get())
                on:click=move |_| {
                    if !disabled.get_untracked() && !loading.get_untracked() {
                        if let Some(cb) = on_click {
                            cb.run(());
                        }
                    }
                }
            >
                {inner}
                <span class="sr-only">{move || aria_label.get()}</span>
            </button>
        }
        .into_any()
    }
}

/// 溢出菜单/下拉项（menuitem 语义内建）。`haspopup_menu` 标记子菜单触发器。
#[component]
pub fn CosMenuItem(
    #[prop(optional, into)] icon: MaybeProp<Icon>,
    #[prop(optional, into)] href: MaybeProp<String>,
    #[prop(optional)] on_click: Option<Callback<()>>,
    #[prop(optional, into)] aria_expanded: MaybeProp<bool>,
    /// 该项打开子菜单（APG aria-haspopup="menu"）。
    #[prop(default = Signal::derive(|| false), into)] haspopup_menu: Signal<bool>,
    #[prop(optional, into)] test_id: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let cls = "cos-menu-item";
    let icon_view = move || icon.get().map(|k| view! { <IconView kind=k size=16/> });
    let children_view = children();
    if href.get_untracked().is_some() {
        view! {
            <a class=cls role="menuitem" href=Signal::derive(move || href.get()) data-testid=move || test_id.get()
                aria-haspopup=move || haspopup_menu.get().then_some("menu")
                aria-expanded=move || aria_expanded.get().map(|v| v.to_string())
                on:click=move |_| {
                    if let Some(cb) = on_click { cb.run(()); }
                }>
                {icon_view}{children_view}
            </a>
        }
        .into_any()
    } else {
        view! {
            <button type="button" class=cls role="menuitem" data-testid=move || test_id.get()
                aria-haspopup=move || haspopup_menu.get().then_some("menu")
                aria-expanded=move || aria_expanded.get().map(|v| v.to_string())
                on:click=move |_| {
                    if let Some(cb) = on_click {
                        cb.run(());
                    }
                }>
                {icon_view}{children_view}
            </button>
        }
        .into_any()
    }
}
