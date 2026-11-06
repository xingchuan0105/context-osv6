use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthUserDto {
    pub id: String,
    pub email: String,
    #[serde(default)]
    pub full_name: String,
    pub bio: Option<String>,
    pub contact_url: Option<String>,
    pub avatar_url: Option<String>,
    pub banner_url: Option<String>,
    #[serde(default)]
    pub public_profile_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateProfileRequest {
    pub full_name: Option<String>,
    pub bio: Option<String>,
    pub contact_url: Option<String>,
    pub public_profile_enabled: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthPayload {
    pub token: String,
    pub user: AuthUserDto,
    pub reset_ticket: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthEnvelope {
    pub success: bool,
    pub data: Option<AuthPayload>,
    pub error: Option<String>,
}

/// 注册请求：浏览器、后端与本地部署共用的唯一契约。
///
/// 法律版本字段在类型上是可选的，因为「缺哪个版本」要返回可操作的
/// `consent_required`（400），而不是 serde 反序列化失败的 422。后端仍要求
/// 两个字段都等于当前发布的版本，前端从法律页常量取值后填入。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
    #[serde(default)]
    pub full_name: Option<String>,
    /// 用户服务协议版本号；缺失或为空 → `consent_required`。
    #[serde(default)]
    pub terms_version: Option<String>,
    /// 隐私政策版本号；缺失或为空 → `consent_required`。
    #[serde(default)]
    pub privacy_version: Option<String>,
    /// 邀请码（ADR-0010 PR4）。无效或超额的邀请码不阻塞注册。
    #[serde(default)]
    pub referral_code: Option<String>,
    /// 首触营销归因；只写入 `user_registered` 事件 metadata，不影响注册结果。
    #[serde(default)]
    pub marketing: Option<RegisterMarketing>,
}

/// 首触营销归因（落地页 UTM + referrer + 落地路径）。
///
/// 只承载可安全落库的归因事实：不含完整 referrer URL、查询串或任何用户标识。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RegisterMarketing {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub utm_source: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub utm_medium: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub utm_campaign: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub utm_content: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub utm_term: Option<String>,
    /// 外部 referrer 的 origin（如 `https://www.google.com`），不含路径与查询串。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub referrer: Option<String>,
    /// 首触落地路径（站内路径，不含查询串）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub landing_path: Option<String>,
}

impl RegisterMarketing {
    /// 剔除空值后的归因字段，顺序固定，便于事件 metadata 可比。
    pub fn non_empty_pairs(&self) -> Vec<(&'static str, &str)> {
        fn clean(value: &Option<String>) -> Option<&str> {
            value.as_deref().map(str::trim).filter(|v| !v.is_empty())
        }
        let mut pairs = Vec::new();
        if let Some(v) = clean(&self.utm_source) {
            pairs.push(("utm_source", v));
        }
        if let Some(v) = clean(&self.utm_medium) {
            pairs.push(("utm_medium", v));
        }
        if let Some(v) = clean(&self.utm_campaign) {
            pairs.push(("utm_campaign", v));
        }
        if let Some(v) = clean(&self.utm_content) {
            pairs.push(("utm_content", v));
        }
        if let Some(v) = clean(&self.utm_term) {
            pairs.push(("utm_term", v));
        }
        if let Some(v) = clean(&self.referrer) {
            pairs.push(("referrer", v));
        }
        if let Some(v) = clean(&self.landing_path) {
            pairs.push(("landing_path", v));
        }
        pairs
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangePasswordRequest {
    pub old_password: String,
    pub new_password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendResetCodeRequest {
    pub email: String,
    pub lang: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerifyResetCodeRequest {
    pub email: String,
    pub code: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfirmResetPasswordRequest {
    pub reset_ticket: String,
    pub new_password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthRuntimeCapabilitiesResponse {
    pub password_reset_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmptyResponse {}

/// `POST /api/v1/auth/agent-token`：为 agent/CLI 签发短时用户 JWT。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentTokenRequest {
    #[serde(default)]
    pub ttl_minutes: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentTokenPayload {
    pub token: String,
    pub expires_at: String,
    pub ttl_minutes: u32,
    pub token_kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentTokenEnvelope {
    pub success: bool,
    #[serde(default)]
    pub data: Option<AgentTokenPayload>,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationRow {
    pub id: String,
    pub owner_user_id: String,
    pub user_id: String,
    pub event_type: String,
    pub title: String,
    pub body: String,
    #[serde(default)]
    pub data: BTreeMap<String, serde_json::Value>,
    #[serde(default)]
    pub read_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationsResponse {
    pub notifications: Vec<NotificationRow>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn attributed() -> RegisterRequest {
        RegisterRequest {
            email: "reader@example.com".to_string(),
            password: "password123".to_string(),
            full_name: Some("Reader".to_string()),
            terms_version: Some("2026-06-13".to_string()),
            privacy_version: Some("2026-06-13".to_string()),
            referral_code: None,
            marketing: Some(RegisterMarketing {
                utm_source: Some("portal".to_string()),
                utm_medium: Some("hero".to_string()),
                utm_campaign: Some("signup".to_string()),
                utm_content: None,
                utm_term: None,
                referrer: Some("https://www.google.com".to_string()),
                landing_path: Some("/scenarios/pdf-qa".to_string()),
            }),
        }
    }

    #[test]
    fn register_request_carries_legal_versions_and_marketing() {
        let json = serde_json::to_value(attributed()).expect("serialize");
        assert_eq!(json["terms_version"], "2026-06-13");
        assert_eq!(json["privacy_version"], "2026-06-13");
        assert_eq!(json["marketing"]["utm_source"], "portal");
        assert!(json.get("local").is_none(), "local flag is backend-internal");
    }

    #[test]
    fn marketing_omits_empty_fields_on_the_wire() {
        let json = serde_json::to_value(RegisterMarketing::default()).expect("serialize");
        assert_eq!(json, serde_json::json!({}));
    }

    #[test]
    fn attribution_pairs_keep_field_order_and_drop_blanks() {
        let marketing = RegisterMarketing {
            utm_source: Some("portal".to_string()),
            utm_medium: Some("   ".to_string()),
            utm_campaign: Some("signup".to_string()),
            landing_path: Some("/".to_string()),
            ..Default::default()
        };
        assert_eq!(
            marketing.non_empty_pairs(),
            vec![
                ("utm_source", "portal"),
                ("utm_campaign", "signup"),
                ("landing_path", "/"),
            ]
        );
    }

    #[test]
    fn legacy_three_field_payloads_still_deserialize() {
        // 旧客户端只发 email/password/full_name：缺法律版本必须能被识别为
        // `consent_required`，而不是反序列化失败。
        let request: RegisterRequest =
            serde_json::from_str(r#"{"email":"a@b.co","password":"password123"}"#)
                .expect("deserialize");
        assert!(request.terms_version.is_none());
        assert!(request.marketing.is_none());
    }
}
