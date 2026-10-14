//! 图标体系：单源枚举 + 内联 SVG 组件。
//! 规范见 docs/design/2026-09-27-icon-system.md：24 网格、stroke=currentColor、
//! stroke-width=1.5、round caps/joins；装饰图标 svg 本体 aria-hidden，
//! 表意由宿主按钮的 aria-label(i18n) 承担。
use leptos::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    // 导航 / 功能
    Chat,
    Workspace,
    Sidebar,
    Plus,
    Bell,
    User,
    Settings,
    Shield,
    Help,
    Globe,
    Sun,
    Moon,
    Search,
    Logout,
    // 操作 / 点击
    Send,
    Stop,
    Retry,
    Attach,
    Copy,
    ThumbUp,
    ThumbDown,
    Pin,
    Pencil,
    Trash,
    DotsVertical,
    Layers,
    Close,
    Download,
    Upload,
    Link,
    Key,
    Eye,
    EyeOff,
    Check,
    // 链接 / 方向
    ChevronDown,
    ChevronRight,
    ArrowRight,
    ArrowLeft,
    External,
    Chart,
    Compass,
    // 状态 / 对象
    Spinner,
    Thinking,
    CheckCircle,
    AlertTriangle,
    Info,
    XCircle,
    File,
    Citation,
    Model,
    Lock,
    Mic,
}

/// 图标按钮：`<svg>` 装饰本体 + 宿主承担 aria-label。
#[component]
pub fn IconView(
    kind: Icon,
    #[prop(default = 20)] size: u16,
    #[prop(default = "")] class: &'static str,
) -> impl IntoView {
    view! {
        <svg
            width=size
            height=size
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="1.5"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
            class=class
        >
            {kind.paths()}
        </svg>
    }
}

impl Icon {
    fn paths(self) -> impl IntoView {
        match self {
            // ── 导航 / 功能 ──────────────────────────────────────
            Icon::Chat => view! {
                <path d="M5 4h14a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H9l-6 3V6a2 2 0 0 1 2-2Z"/>
            }.into_any(),
            Icon::Workspace => view! {
                <path d="M3 7V4h7l2 3h9v13H3z"/>
            }.into_any(),
            Icon::Sidebar => view! {
                <rect x="3" y="4" width="18" height="16" rx="3"/><path d="M9 4v16"/>
            }.into_any(),
            Icon::Plus => view! {
                <path d="M12 5v14M5 12h14"/>
            }.into_any(),
            Icon::Bell => view! {
                <path d="M6 9a6 6 0 0 1 12 0c0 5 2 6 2 6H4s2-1 2-6"/><path d="M10 20a2 2 0 0 0 4 0"/>
            }.into_any(),
            Icon::User => view! {
                <path d="M19 21v-2a4 4 0 0 0-4-4H9a4 4 0 0 0-4 4v2"/><circle cx="12" cy="7" r="4"/>
            }.into_any(),
            Icon::Settings => view! {
                <path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z"/><circle cx="12" cy="12" r="3"/>
            }.into_any(),
            Icon::Shield => view! {
                <path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1 1 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/>
            }.into_any(),
            Icon::Help => view! {
                <circle cx="12" cy="12" r="9"/><path d="M9.09 9a3 3 0 0 1 5.83 1c0 2-3 3-3 3"/><path d="M12 17h.01"/>
            }.into_any(),
            Icon::Globe => view! {
                <circle cx="12" cy="12" r="9"/><path d="M3 12h18"/><path d="M12 3a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z"/>
            }.into_any(),
            Icon::Sun => view! {
                <circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41"/>
            }.into_any(),
            Icon::Moon => view! {
                <path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"/>
            }.into_any(),
            Icon::Search => view! {
                <circle cx="11" cy="11" r="7"/><path d="m21 21-4.3-4.3"/>
            }.into_any(),
            Icon::Logout => view! {
                <path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4"/><path d="m16 17 5-5-5-5"/><path d="M21 12H9"/>
            }.into_any(),
            // ── 操作 / 点击 ──────────────────────────────────────
            Icon::Send => view! {
                <path d="M12 19V5m-6 6 6-6 6 6"/>
            }.into_any(),
            Icon::Stop => view! {
                <rect x="6" y="6" width="12" height="12" rx="2" fill="currentColor" stroke="none"/>
            }.into_any(),
            Icon::Mic => view! {
                <rect x="9" y="3" width="6" height="11" rx="3"/><path d="M5 11a7 7 0 0 0 14 0"/><path d="M12 18v3"/>
            }.into_any(),
            Icon::Retry => view! {
                <path d="M20 7v5h-5M20 12a8 8 0 1 0-2 6"/>
            }.into_any(),
            Icon::Attach => view! {
                <path d="m21 11-8 8a6 6 0 0 1-8.5-8.5l9-9a4 4 0 0 1 5.7 5.7l-9 9a2 2 0 0 1-2.8-2.8l8-8"/>
            }.into_any(),
            Icon::Copy => view! {
                <rect x="9" y="9" width="13" height="13" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/>
            }.into_any(),
            Icon::ThumbUp => view! {
                <path d="M7 10v12"/><path d="M15 5.88 14 10h5.83a2 2 0 0 1 1.92 2.56l-2.33 8A2 2 0 0 1 17.5 22H4a2 2 0 0 1-2-2v-8a2 2 0 0 1 2-2h2.76a2 2 0 0 0 1.79-1.11L12 2a3.13 3.13 0 0 1 3 3.88Z"/>
            }.into_any(),
            Icon::ThumbDown => view! {
                <path d="M17 14V2"/><path d="M9 18.12 10 14H4.17a2 2 0 0 1-1.92-2.56l2.33-8A2 2 0 0 1 6.5 2H20a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-2.76a2 2 0 0 0-1.79 1.11L12 22a3.13 3.13 0 0 1-3-3.88Z"/>
            }.into_any(),
            Icon::Pin => view! {
                <path d="M12 17v5"/><path d="M9 10.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V7h1a2 2 0 0 0 0-4H8a2 2 0 0 0 0 4h1z"/>
            }.into_any(),
            Icon::Pencil => view! {
                <path d="M17 3a2.85 2.83 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5Z"/><path d="m15 5 4 4"/>
            }.into_any(),
            Icon::Trash => view! {
                <path d="M3 6h18"/><path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6"/><path d="M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"/><path d="M10 11v6M14 11v6"/>
            }.into_any(),
            Icon::DotsVertical => view! {
                <circle cx="12" cy="5" r="1" fill="currentColor" stroke="none"/><circle cx="12" cy="12" r="1" fill="currentColor" stroke="none"/><circle cx="12" cy="19" r="1" fill="currentColor" stroke="none"/>
            }.into_any(),
            Icon::Layers => view! {
                <path d="m12.83 2.18a2 2 0 0 0-1.66 0L2.6 6.08a1 1 0 0 0 0 1.83l8.58 3.91a2 2 0 0 0 1.66 0l8.58-3.9a1 1 0 0 0 0-1.83Z"/><path d="m22 17.65-9.17 4.16a2 2 0 0 1-1.66 0L2 17.65"/><path d="m22 12.65-9.17 4.16a2 2 0 0 1-1.66 0L2 12.65"/>
            }.into_any(),
            Icon::Close => view! {
                <path d="M18 6 6 18M6 6l12 12"/>
            }.into_any(),
            Icon::Download => view! {
                <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><path d="m7 10 5 5 5-5"/><path d="M12 15V3"/>
            }.into_any(),
            Icon::Upload => view! {
                <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><path d="m17 8-5-5-5 5"/><path d="M12 3v12"/>
            }.into_any(),
            Icon::Link => view! {
                <path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"/><path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"/>
            }.into_any(),
            Icon::Key => view! {
                <circle cx="8" cy="15.5" r="4.5"/><path d="m10.85 12.65 8.65-8.65"/><path d="m18 5 3 3"/><path d="m15 8 3 3"/>
            }.into_any(),
            Icon::Eye => view! {
                <path d="M2 12s3-7 10-7 10 7 10 7-3 7-10 7-10-7-10-7Z"/><circle cx="12" cy="12" r="3"/>
            }.into_any(),
            Icon::EyeOff => view! {
                <path d="M10.73 5.08A10.4 10.4 0 0 1 12 5c7 0 10 7 10 7a13.2 13.2 0 0 1-1.67 2.68"/><path d="M6.61 6.61A13.5 13.5 0 0 0 2 12s3 7 10 7a9.7 9.7 0 0 0 5.39-1.61"/><path d="m2 2 20 20"/><path d="M9.88 9.88a3 3 0 1 0 4.24 4.24"/>
            }.into_any(),
            Icon::Check => view! {
                <path d="M20 6 9 17l-5-5"/>
            }.into_any(),
            // ── 链接 / 方向 ──────────────────────────────────────
            Icon::ChevronDown => view! {
                <path d="m6 9 6 6 6-6"/>
            }.into_any(),
            Icon::ChevronRight => view! {
                <path d="m9 18 6-6-6-6"/>
            }.into_any(),
            Icon::ArrowRight => view! {
                <path d="M5 12h14"/><path d="m12 5 7 7-7 7"/>
            }.into_any(),
            Icon::ArrowLeft => view! {
                <path d="M19 12H5"/><path d="m12 19-7-7 7-7"/>
            }.into_any(),
            Icon::External => view! {
                <path d="M15 3h6v6"/><path d="M10 14 21 3"/><path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"/>
            }.into_any(),
            Icon::Chart => view! {
                <path d="M3 3v16a2 2 0 0 0 2 2h16"/><path d="M7 13v4M12 9v8M17 5v12"/>
            }.into_any(),
            Icon::Compass => view! {
                <circle cx="12" cy="12" r="9"/><path d="m15.5 8.5-2 5-5 2 2-5z"/>
            }.into_any(),
            // ── 状态 / 对象 ──────────────────────────────────────
            Icon::Spinner => view! {
                <circle cx="12" cy="12" r="9" stroke-opacity="0.25"/><path d="M21 12a9 9 0 0 0-6.22-8.56"/>
            }.into_any(),
            Icon::Thinking => view! {
                // 品牌节点脉冲：配色对齐产品 mark 的 accent node
                <circle cx="12" cy="12" r="4.5" fill="var(--cos-accent)" stroke="none" class="icon-thinking-node"/>
            }.into_any(),
            Icon::CheckCircle => view! {
                <path d="M21.8 10A10 10 0 1 1 17 3.34"/><path d="m9 11 3 3L22 4"/>
            }.into_any(),
            Icon::AlertTriangle => view! {
                <path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3"/><path d="M12 9v4"/><path d="M12 17h.01"/>
            }.into_any(),
            Icon::Info => view! {
                <circle cx="12" cy="12" r="9"/><path d="M12 16v-4"/><path d="M12 8h.01"/>
            }.into_any(),
            Icon::XCircle => view! {
                <circle cx="12" cy="12" r="9"/><path d="m15 9-6 6"/><path d="m9 9 6 6"/>
            }.into_any(),
            Icon::File => view! {
                <path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/>
            }.into_any(),
            Icon::Citation => view! {
                <path d="M3 21c3 0 7-1 7-8V5c0-1.25-.756-2.017-2-2H4c-1.25 0-2 .75-2 1.972V11c0 1.25.75 2 2 2 1 0 1 0 1 1v1c0 1-1 2-2 2s-1 .008-1 1.031V20c0 1 0 1 1 1z"/><path d="M15 21c3 0 7-1 7-8V5c0-1.25-.75-2.016-2-2h-4c-1.25 0-2 .75-2 1.972V11c0 1.25.75 2 2 2h.75c0 2.25.25 4-2.75 4v3c0 1 0 1 1 1z"/>
            }.into_any(),
            Icon::Model => view! {
                <rect x="4" y="4" width="16" height="16" rx="2"/><rect x="9" y="9" width="6" height="6"/><path d="M9 2v2M15 2v2M9 20v2M15 20v2M2 9h2M2 15h2M20 9h2M20 15h2"/>
            }.into_any(),
            Icon::Lock => view! {
                <rect x="3" y="11" width="18" height="11" rx="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/>
            }.into_any(),
        }
    }
}

/// 产品 mark（Context OS）：plate=前景墨、ink=底色、node=accent。
/// 几何与 assets/brand/context-os-mark.svg 一致；静态文件仅服务 favicon/外链。
#[component]
pub fn ContextOsMark(#[prop(default = 24)] size: u16) -> impl IntoView {
    view! {
        <svg width=size height=size viewBox="0 0 76 76" fill="none" aria-hidden="true" class="cos-mark">
            <rect width="76" height="76" rx="18" fill="var(--cos-text)"/>
            <rect x="0.75" y="0.75" width="74.5" height="74.5" rx="17.25" stroke="var(--cos-bg)" stroke-opacity="0.35" stroke-width="1.5"/>
            <path d="M34 16C26.82 16 21 21.82 21 29V47C21 54.18 26.82 60 34 60" stroke="var(--cos-bg)" stroke-linecap="round" stroke-linejoin="round" stroke-width="2.4"/>
            <path d="M42 16C49.18 16 55 21.82 55 29V47C55 54.18 49.18 60 42 60" stroke="var(--cos-bg)" stroke-linecap="round" stroke-linejoin="round" stroke-width="2.4"/>
            <circle cx="47" cy="44.5" r="4" fill="var(--cos-accent)"/>
        </svg>
    }
}
