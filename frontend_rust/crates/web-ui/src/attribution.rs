//! 首触营销归因：落地页 UTM / referrer / 落地路径只保存一次，注册时随
//! `contracts::auth::RegisterRequest.marketing` 上送，后端写入 `user_registered`
//! 事件 metadata。
//!
//! 口径：
//! - 「首触」= 第一次带归因信号的公开页访问（任一 UTM 或外部 referrer）。
//!   纯直接访问不落库，否则后续广告点击会被先前的直接访问吞掉。落库后不再
//!   覆盖，回归自然流量或重复点击广告都不会改写首触。
//! - 白名单字段：`utm_source/medium/campaign/content/term`、`referrer`（仅
//!   origin，不含路径与查询串）、`landing_path`（仅公开营销页，避免把
//!   `/shared/kb/:token` 这类含凭证的路径存进事件）。
//! - 无服务端采集：首触只能来自浏览器运行时，SSR 下是 no-op。

use contracts::auth::RegisterMarketing;

pub const ATTRIBUTION_STORAGE_KEY: &str = "avrag.marketing.first_touch.v1";

const MAX_FIELD_CHARS: usize = 120;

/// 允许作为 `landing_path` 的公开页前缀（真实路由见 `app.rs`）。
/// 不在表内的路径不记录，宁缺勿把含凭证的 URL 写进事件：
/// `/shared/kb/:token`、`/invite/:workspace_id/:member_id` 等一律不采集。
const PUBLIC_LANDING_PREFIXES: &[&str] = &[
    "/register",
    "/login",
    "/reset-password",
    "/pricing",
    "/en/pricing",
    "/help",
    "/en/help",
    "/integrations",
    "/en/integrations",
    "/compare",
    "/en/compare",
    "/scenarios",
    "/en/scenarios",
    "/legal",
    "/en/legal",
];

/// 原始首触信号（浏览器读取结果，未去重、未归类）。
pub struct FirstTouch<'a> {
    pub referrer: Option<&'a str>,
    pub landing_path: Option<&'a str>,
    pub utm_source: Option<&'a str>,
    pub utm_medium: Option<&'a str>,
    pub utm_campaign: Option<&'a str>,
    pub utm_content: Option<&'a str>,
    pub utm_term: Option<&'a str>,
}

/// 归因判定：无任何信号的直接访问返回 `None`（不落库）。
pub fn compose_first_touch(touch: FirstTouch<'_>, self_origin: Option<&str>) -> Option<RegisterMarketing> {
    let referrer = touch
        .referrer
        .and_then(origin_of)
        .filter(|origin| Some(origin.as_str()) != self_origin);
    let mut marketing = RegisterMarketing {
        utm_source: touch.utm_source.and_then(sanitize_field),
        utm_medium: touch.utm_medium.and_then(sanitize_field),
        utm_campaign: touch.utm_campaign.and_then(sanitize_field),
        utm_content: touch.utm_content.and_then(sanitize_field),
        utm_term: touch.utm_term.and_then(sanitize_field),
        referrer: referrer.clone(),
        landing_path: touch.landing_path.and_then(sanitize_landing_path),
    };

    // 无 UTM 的外部来源按 referral 归因，避免 source/medium 双空。
    if marketing.utm_source.is_none() {
        marketing.utm_source = referrer.as_deref().and_then(origin_host);
    }
    if marketing.utm_medium.is_none() && marketing.utm_source.is_some() {
        marketing.utm_medium = Some("referral".to_string());
    }

    let attributed = marketing.utm_source.is_some()
        || marketing.utm_campaign.is_some()
        || marketing.referrer.is_some();
    attributed.then_some(marketing)
}

/// `https://host/path?q` → `https://host`；非 http(s) 或不完整返回 None。
fn origin_of(url: &str) -> Option<String> {
    let trimmed = url.trim();
    let scheme_end = trimmed.find("://")?;
    let scheme = &trimmed[..scheme_end];
    if !matches!(scheme, "http" | "https") {
        return None;
    }
    let rest = &trimmed[scheme_end + 3..];
    let host_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let host = &rest[..host_end];
    if host.is_empty() {
        return None;
    }
    sanitize_field(&format!("{scheme}://{host}"))
}

fn origin_host(origin: &str) -> Option<String> {
    let rest = origin.split_once("://").map(|(_, r)| r)?;
    sanitize_field(rest)
}

fn sanitize_landing_path(path: &str) -> Option<String> {
    let path = path.split(['?', '#']).next().unwrap_or_default();
    let public = path == "/"
        || path == "/en"
        || PUBLIC_LANDING_PREFIXES
            .iter()
            .any(|prefix| path.starts_with(*prefix));
    if !public {
        return None;
    }
    sanitize_field(path)
}

/// 去首尾空白、去控制字符、按字符数截断；空串归一为 None。
fn sanitize_field(value: &str) -> Option<String> {
    let cleaned: String = value
        .trim()
        .chars()
        .filter(|c| !c.is_control())
        .take(MAX_FIELD_CHARS)
        .collect();
    let cleaned = cleaned.trim();
    (!cleaned.is_empty()).then(|| cleaned.to_string())
}

#[cfg(not(target_arch = "wasm32"))]
pub fn capture_first_touch() {}

#[cfg(not(target_arch = "wasm32"))]
pub fn read_first_touch() -> Option<RegisterMarketing> {
    None
}

#[cfg(not(target_arch = "wasm32"))]
pub fn clear_first_touch() {}

#[cfg(target_arch = "wasm32")]
pub use wasm::{capture_first_touch, clear_first_touch, read_first_touch};

#[cfg(target_arch = "wasm32")]
mod wasm {
    use super::*;

    fn storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok().flatten()
    }

    pub fn capture_first_touch() {
        let Some(storage) = storage() else { return };
        if storage
            .get_item(ATTRIBUTION_STORAGE_KEY)
            .ok()
            .flatten()
            .is_some()
        {
            return;
        }
        let Some(window) = web_sys::window() else { return };
        let location = window.location();
        let search = location.search().unwrap_or_default();
        let params = web_sys::UrlSearchParams::new_with_str(&search).ok();
        let param = |key: &str| params.as_ref().and_then(|p| p.get(key));
        let (source, medium, campaign, content, term) = (
            param("utm_source"),
            param("utm_medium"),
            param("utm_campaign"),
            param("utm_content"),
            param("utm_term"),
        );
        let pathname = location.pathname().ok();
        let referrer = window
            .document()
            .map(|doc| doc.referrer())
            .filter(|referrer| !referrer.is_empty());
        let self_origin = location.origin().ok();

        let Some(marketing) = compose_first_touch(
            FirstTouch {
                referrer: referrer.as_deref(),
                landing_path: pathname.as_deref(),
                utm_source: source.as_deref(),
                utm_medium: medium.as_deref(),
                utm_campaign: campaign.as_deref(),
                utm_content: content.as_deref(),
                utm_term: term.as_deref(),
            },
            self_origin.as_deref(),
        ) else {
            return;
        };

        if let Ok(raw) = serde_json::to_string(&marketing) {
            let _ = storage.set_item(ATTRIBUTION_STORAGE_KEY, &raw);
        }
    }

    pub fn read_first_touch() -> Option<RegisterMarketing> {
        let raw = storage()?.get_item(ATTRIBUTION_STORAGE_KEY).ok().flatten()?;
        serde_json::from_str(&raw).ok()
    }

    pub fn clear_first_touch() {
        if let Some(storage) = storage() {
            let _ = storage.remove_item(ATTRIBUTION_STORAGE_KEY);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn touch() -> FirstTouch<'static> {
        FirstTouch {
            referrer: None,
            landing_path: Some("/scenarios/pdf-qa"),
            utm_source: None,
            utm_medium: None,
            utm_campaign: None,
            utm_content: None,
            utm_term: None,
        }
    }

    #[test]
    fn direct_visit_records_nothing() {
        assert!(compose_first_touch(touch(), None).is_none());
    }

    #[test]
    fn utm_is_kept_with_public_landing_path() {
        let marketing = compose_first_touch(
            FirstTouch {
                utm_source: Some("portal"),
                utm_medium: Some("hero"),
                utm_campaign: Some("signup"),
                ..touch()
            },
            None,
        )
        .expect("utm attributed");
        assert_eq!(marketing.utm_source.as_deref(), Some("portal"));
        assert_eq!(marketing.utm_campaign.as_deref(), Some("signup"));
        assert_eq!(marketing.landing_path.as_deref(), Some("/scenarios/pdf-qa"));
        assert!(marketing.referrer.is_none());
    }

    #[test]
    fn external_referrer_becomes_referral_attribution() {
        let marketing = compose_first_touch(
            FirstTouch {
                referrer: Some("https://www.google.com/search?q=pdf+ai"),
                landing_path: Some("/"),
                ..touch()
            },
            Some("https://app.contextlm.top"),
        )
        .expect("referral attributed");
        assert_eq!(marketing.referrer.as_deref(), Some("https://www.google.com"));
        assert_eq!(marketing.utm_source.as_deref(), Some("www.google.com"));
        assert_eq!(marketing.utm_medium.as_deref(), Some("referral"));
    }

    #[test]
    fn same_origin_referrer_is_not_attribution() {
        assert!(
            compose_first_touch(
                FirstTouch {
                    referrer: Some("https://app.contextlm.top/help"),
                    ..touch()
                },
                Some("https://app.contextlm.top"),
            )
            .is_none()
        );
    }

    #[test]
    fn brand_site_register_landing_is_kept() {
        // 品牌站主 CTA 直接落到 /register?utm_…，这条路径才是最关键的首触。
        let marketing = compose_first_touch(
            FirstTouch {
                utm_source: Some("portal"),
                landing_path: Some("/register"),
                ..touch()
            },
            None,
        )
        .expect("utm attributed");
        assert_eq!(marketing.landing_path.as_deref(), Some("/register"));
    }

    #[test]
    fn invite_links_never_land_in_attribution() {
        let marketing = compose_first_touch(
            FirstTouch {
                utm_source: Some("portal"),
                landing_path: Some("/invite/ws-123/member-456"),
                ..touch()
            },
            None,
        )
        .expect("utm attributed");
        assert!(marketing.landing_path.is_none());
    }

    #[test]
    fn share_tokens_never_land_in_attribution() {
        let marketing = compose_first_touch(
            FirstTouch {
                utm_source: Some("portal"),
                landing_path: Some("/shared/kb/secret-token?x=1"),
                ..touch()
            },
            None,
        )
        .expect("utm attributed");
        assert!(marketing.landing_path.is_none());
    }

    #[test]
    fn long_and_control_char_values_are_trimmed() {
        let long = "a".repeat(400);
        let marketing = compose_first_touch(
            FirstTouch {
                utm_source: Some(&long),
                utm_medium: Some("nav\u{0000}\n"),
                ..touch()
            },
            None,
        )
        .expect("utm attributed");
        assert_eq!(marketing.utm_source.unwrap().chars().count(), MAX_FIELD_CHARS);
        assert_eq!(marketing.utm_medium.as_deref(), Some("nav"));
    }
}
