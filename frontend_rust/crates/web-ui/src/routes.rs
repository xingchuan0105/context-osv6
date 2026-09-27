/// 现行 route family 清单：只保留导航 parity 需要的 id/href。
/// 真实路由定义见 `app.rs` 的 `path!` 声明；这里不再维护平行的
/// render/auth/noindex 元数据（之前从未被消费，是漂移源）。

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RouteFamily {
    pub id: &'static str,
    pub href: &'static str,
}

pub const ROUTE_FAMILIES: &[RouteFamily] = &[
    RouteFamily { id: "chat", href: "/chat" },
    RouteFamily { id: "dashboard", href: "/dashboard" },
    RouteFamily { id: "share-traffic", href: "/dashboard/analytics" },
    RouteFamily { id: "settings", href: "/settings" },
    RouteFamily { id: "providers", href: "/settings?tab=providers" },
    RouteFamily { id: "billing", href: "/settings?tab=billing" },
    RouteFamily { id: "pricing", href: "/pricing" },
    RouteFamily { id: "topup", href: "/pricing#topup" },
    RouteFamily { id: "desktop", href: "/desktop" },
    RouteFamily { id: "help", href: "/help" },
    RouteFamily { id: "api-access", href: "/help/api-access" },
    RouteFamily { id: "legal", href: "/legal" },
    RouteFamily { id: "legal-terms", href: "/legal/terms" },
    RouteFamily { id: "legal-privacy", href: "/legal/privacy" },
    RouteFamily { id: "legal-licenses", href: "/legal/licenses" },
];

/// Canonical in-app destinations used by shell chrome (PRODUCT_IA §4).
pub mod dest {
    pub const CHAT: &str = "/chat";
    pub const DASHBOARD: &str = "/dashboard";
    pub const SHARE_TRAFFIC: &str = "/dashboard/analytics";
    pub const SETTINGS: &str = "/settings";
    pub const PRICING: &str = "/pricing";
    pub const TOPUP: &str = "/pricing#topup";
    pub const DESKTOP: &str = "/desktop";
    pub const HELP: &str = "/help";
    pub const API_ACCESS: &str = "/help/api-access";
    pub const LEGAL: &str = "/legal";
    pub const LEGAL_TERMS: &str = "/legal/terms";
    pub const LEGAL_PRIVACY: &str = "/legal/privacy";
    pub const LEGAL_LICENSES: &str = "/legal/licenses";
}

pub const SHELL_ENTRY_HREFS: &[&str] = &[
    dest::CHAT,
    dest::DASHBOARD,
    dest::SHARE_TRAFFIC,
    dest::SETTINGS,
    dest::PRICING,
    dest::TOPUP,
    dest::DESKTOP,
    dest::HELP,
    dest::API_ACCESS,
    dest::LEGAL,
    dest::LEGAL_TERMS,
    dest::LEGAL_PRIVACY,
    dest::LEGAL_LICENSES,
];
