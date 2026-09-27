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

fn btn_class(kind: CosButtonKind, size: CosButtonSize, extra: &'static str) -> String {
    let mut c = String::from("cos-btn");
    match kind {
        CosButtonKind::Primary => c.push_str(" cos-btn--primary"),
        CosButtonKind::Danger => c.push_str(" cos-btn--danger"),
        CosButtonKind::Default => {}
    }
    match size {
        CosButtonSize::Sm => c.push_str(" cos-btn--sm"),
        CosButtonSize::Lg => c.push_str(" cos-btn--lg"),
        CosButtonSize::Md => {}
    }
    if !extra.is_empty() {
        c.push(' ');
        c.push_str(extra);
    }
    c
}

fn icon_btn_class(kind: CosButtonKind, size: CosButtonSize, extra: &'static str) -> String {
    let mut c = String::from("cos-icon-btn");
    match kind {
        CosButtonKind::Primary => c.push_str(" cos-icon-btn--primary"),
        CosButtonKind::Danger => c.push_str(" cos-icon-btn--danger"),
        CosButtonKind::Default => {}
    }
    match size {
        CosButtonSize::Sm => c.push_str(" cos-icon-btn--sm"),
        CosButtonSize::Lg => c.push_str(" cos-icon-btn--lg"),
        CosButtonSize::Md => {}
    }
    if !extra.is_empty() {
        c.push(' ');
        c.push_str(extra);
    }
    c
}

/// 文字/图文按钮。传 `href` 渲染 <a>（导航语义），否则 <button>（动作语义）。
#[component]
pub fn CosButton(
    #[prop(optional)] kind: CosButtonKind,
    #[prop(optional)] size: CosButtonSize,
    #[prop(optional)] icon: Option<Icon>,
    #[prop(optional)] href: Option<Signal<String>>,
    #[prop(optional)] on_click: Option<Callback<()>>,
    #[prop(default = "button")] button_type: &'static str,
    #[prop(default = Signal::derive(|| false))] disabled: Signal<bool>,
    #[prop(optional)] test_id: Option<&'static str>,
    #[prop(optional)] aria_label: Option<Signal<String>>,
    /// 附加语义类（场景钩子，非样式变体）。
    #[prop(optional)] class: &'static str,
    children: Children,
) -> impl IntoView {
    let cls = btn_class(kind, size, class);
    let icon_view = icon.map(|k| view! { <IconView kind=k size=16/> });
    match href {
        Some(href) => view! {
            <a class=cls href=move || href.get() data-testid=test_id aria-label=move || aria_label.map(|l| l.get())>
                {icon_view}{children()}
            </a>
        }
        .into_any(),
        None => view! {
            <button
                type=button_type
                class=cls
                disabled=move || disabled.get()
                data-testid=test_id
                aria-label=move || aria_label.map(|l| l.get())
                on:click=move |_| {
                    if !disabled.get_untracked() {
                        if let Some(cb) = on_click {
                            cb.run(());
                        }
                    }
                }
            >
                {icon_view}{children()}
            </button>
        }
        .into_any(),
    }
}

/// 图标按钮。`aria_label` 必填——无可见文字的按钮必须可命名。
#[component]
pub fn CosIconButton(
    icon: Icon,
    aria_label: Signal<String>,
    #[prop(optional)] kind: CosButtonKind,
    #[prop(optional)] size: CosButtonSize,
    #[prop(optional)] href: Option<Signal<String>>,
    #[prop(optional)] on_click: Option<Callback<()>>,
    #[prop(default = Signal::derive(|| false))] disabled: Signal<bool>,
    #[prop(optional)] pressed: Option<Signal<bool>>,
    #[prop(optional)] test_id: Option<&'static str>,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    let cls = icon_btn_class(kind, size, class);
    let icon_size = match size {
        CosButtonSize::Sm => 14,
        CosButtonSize::Md | CosButtonSize::Lg => 16,
    };
    match href {
        Some(href) => view! {
            <a class=cls href=move || href.get() data-testid=test_id
                aria-label=move || aria_label.get()
                aria-pressed=move || pressed.map(|p| p.get().to_string())>
                <IconView kind=icon size=icon_size/>
            </a>
        }
        .into_any(),
        None => view! {
            <button
                type="button"
                class=cls
                disabled=move || disabled.get()
                data-testid=test_id
                aria-label=move || aria_label.get()
                aria-pressed=move || pressed.map(|p| p.get().to_string())
                on:click=move |_| {
                    if !disabled.get_untracked() {
                        if let Some(cb) = on_click {
                            cb.run(());
                        }
                    }
                }
            >
                <IconView kind=icon size=icon_size/>
            </button>
        }
        .into_any(),
    }
}

/// 溢出菜单/下拉项。
#[component]
pub fn CosMenuItem(
    #[prop(optional)] icon: Option<Icon>,
    #[prop(optional)] danger: bool,
    #[prop(optional)] href: Option<Signal<String>>,
    #[prop(optional)] on_click: Option<Callback<()>>,
    #[prop(optional)] test_id: Option<&'static str>,
    children: Children,
) -> impl IntoView {
    let cls = if danger { "cos-menu-item cos-menu-item--danger" } else { "cos-menu-item" };
    let icon_view = icon.map(|k| view! { <IconView kind=k size=14/> });
    match href {
        Some(href) => view! {
            <a class=cls role="menuitem" href=move || href.get() data-testid=test_id>{icon_view}{children()}</a>
        }
        .into_any(),
        None => view! {
            <button type="button" class=cls role="menuitem" data-testid=test_id
                on:click=move |_| {
                    if let Some(cb) = on_click {
                        cb.run(());
                    }
                }>
                {icon_view}{children()}
            </button>
        }
        .into_any(),
    }
}
