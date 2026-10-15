use crate::conversation_api::{encode_path_segment, trim_base_url};
use crate::transport::TransportError;
use contracts::share::{
    AccessLogEntry, AccessLogsResponse, MembersResponse, PublicUserShares, ShareAnalyticsResponse,
    ShareSettings, ShareTokenResponse, SharedWorkspacePayload,
};

pub fn share_url(base_url: &str, workspace_id: &str) -> String {
    format!(
        "{}/api/v1/workspaces/{}/share",
        trim_base_url(base_url),
        encode_path_segment(workspace_id)
    )
}

pub fn share_settings_url(base_url: &str, workspace_id: &str) -> String {
    format!(
        "{}/api/v1/workspaces/{}/share/settings",
        trim_base_url(base_url),
        encode_path_segment(workspace_id)
    )
}

pub fn share_analytics_url(base_url: &str, workspace_id: &str) -> String {
    format!(
        "{}/api/v1/workspaces/{}/share/analytics",
        trim_base_url(base_url),
        encode_path_segment(workspace_id)
    )
}

pub fn share_access_logs_url(base_url: &str, workspace_id: &str) -> String {
    format!(
        "{}/api/v1/workspaces/{}/share/access-logs",
        trim_base_url(base_url),
        encode_path_segment(workspace_id)
    )
}

pub fn members_url(base_url: &str, workspace_id: &str) -> String {
    format!(
        "{}/api/v1/workspaces/{}/members",
        trim_base_url(base_url),
        encode_path_segment(workspace_id)
    )
}

pub fn api_keys_url(base_url: &str, workspace_id: &str) -> String {
    format!(
        "{}/api/v1/workspaces/{}/api-keys",
        trim_base_url(base_url),
        encode_path_segment(workspace_id)
    )
}

pub fn api_key_url(base_url: &str, workspace_id: &str, key_id: &str) -> String {
    format!(
        "{}/{}",
        api_keys_url(base_url, workspace_id),
        encode_path_segment(key_id)
    )
}

/// agent-token 挂在 /api/auth 下（不在 /api/v1）。
pub fn agent_token_url(base_url: &str) -> String {
    format!("{}/api/auth/agent-token", trim_base_url(base_url))
}

pub fn parse_api_key_list(body: &[u8]) -> Result<contracts::ApiKeyListResponse, TransportError> {
    serde_json::from_slice(body).map_err(TransportError::from)
}

pub fn parse_created_api_key(body: &[u8]) -> Result<contracts::CreateApiKeyResponse, TransportError> {
    serde_json::from_slice(body).map_err(TransportError::from)
}

/// agent-token 走 { success, data, error } 信封（与 auth 路由一致）。
pub fn parse_agent_token(body: &[u8]) -> Result<contracts::AgentTokenPayload, TransportError> {
    let env: contracts::AgentTokenEnvelope =
        serde_json::from_slice(body).map_err(TransportError::from)?;
    if !env.success {
        return Err(TransportError::Unavailable(
            env.error
                .or(env.message)
                .unwrap_or_else(|| "agent token mint failed".to_string()),
        ));
    }
    env.data.ok_or(TransportError::EmptyBody)
}

pub fn shared_kb_url(base_url: &str, token: &str) -> String {
    format!(
        "{}/api/shared/kb/{}",
        trim_base_url(base_url),
        encode_path_segment(token)
    )
}

pub fn public_user_shares_url(base_url: &str, user_id: &str) -> String {
    format!(
        "{}/api/public/users/{}/shares",
        trim_base_url(base_url),
        encode_path_segment(user_id)
    )
}

pub fn parse_share_token(body: &[u8]) -> Result<ShareTokenResponse, TransportError> {
    serde_json::from_slice(body).map_err(TransportError::from)
}

// ---- wire shapes (avrag-rs share service; bare JSON, no envelope) ----
// contracts::share 中的 ShareSettings/ShareAnalyticsResponse/AccessLogsResponse
// 是视图模型；服务端实际为多 token 结构，此处做 wire → 视图模型适配。

#[derive(serde::Deserialize)]
struct RawShareTokenInfo {
    token: String,
    expires_at: Option<String>,
    revoked_at: Option<String>,
}

#[derive(serde::Deserialize)]
struct RawShareSettings {
    access_level: String,
    allow_download: bool,
    /// Daily anonymous visitor question cap; 0 = unlimited. Server default is 10.
    #[serde(default = "default_anon_question_limit")]
    anon_question_limit: i32,
    #[serde(default)]
    share_tokens: Vec<RawShareTokenInfo>,
}

fn default_anon_question_limit() -> i32 {
    10
}

#[derive(serde::Deserialize)]
struct RawShareAnalytics {
    total_views: i64,
    created_at: Option<String>,
}

#[derive(serde::Deserialize)]
struct RawShareAccessLog {
    id: String,
    share_token: String,
    action: String,
    accessed_at: i64,
}

/// 当前可用 token：首个未撤销者；无未撤销时回落首个（用于展示过期态）。
fn live_token(raw: &RawShareSettings) -> Option<&RawShareTokenInfo> {
    raw.share_tokens
        .iter()
        .find(|token| token.revoked_at.is_none())
        .or_else(|| raw.share_tokens.first())
}

pub fn parse_share_settings(body: &[u8]) -> Result<ShareSettings, TransportError> {
    let raw: RawShareSettings = serde_json::from_slice(body).map_err(TransportError::from)?;
    let (share_token, expires_at) = live_token(&raw)
        .map(|t| (t.token.clone(), t.expires_at.clone()))
        .unwrap_or_default();
    Ok(ShareSettings {
        share_token,
        access_level: raw.access_level,
        expires_at,
        allow_download: raw.allow_download,
        anon_question_limit: raw.anon_question_limit,
    })
}

pub fn parse_share_analytics(body: &[u8]) -> Result<ShareAnalyticsResponse, TransportError> {
    let entries: Vec<RawShareAnalytics> =
        serde_json::from_slice(body).map_err(TransportError::from)?;
    let total_views = entries.iter().map(|entry| entry.total_views).sum();
    let total_unique_visitors = entries.len() as i64;
    let mut views_by_day = std::collections::BTreeMap::<String, i64>::new();
    for entry in entries {
        let day = entry
            .created_at
            .as_deref()
            .unwrap_or("unknown")
            .chars()
            .take(10)
            .collect::<String>();
        *views_by_day.entry(day).or_insert(0) += entry.total_views;
    }
    Ok(ShareAnalyticsResponse {
        total_views,
        total_unique_visitors,
        views_by_day,
    })
}

pub fn parse_access_logs(body: &[u8]) -> Result<AccessLogsResponse, TransportError> {
    let raw: Vec<RawShareAccessLog> = serde_json::from_slice(body).map_err(TransportError::from)?;
    Ok(AccessLogsResponse {
        logs: raw
            .into_iter()
            .map(|log| AccessLogEntry {
                id: log.id,
                visitor_id: log.share_token,
                accessed_at: log.accessed_at.to_string(),
                action: log.action,
            })
            .collect(),
    })
}

pub fn parse_members(body: &[u8]) -> Result<MembersResponse, TransportError> {
    serde_json::from_slice(body).map_err(TransportError::from)
}

pub fn parse_shared_workspace(body: &[u8]) -> Result<SharedWorkspacePayload, TransportError> {
    #[derive(serde::Deserialize)]
    struct SharedResponse {
        success: bool,
        data: Option<SharedWorkspacePayload>,
        error: Option<String>,
    }
    let response: SharedResponse = serde_json::from_slice(body)?;
    if !response.success {
        return Err(TransportError::Unavailable(response.error.unwrap_or_else(|| "Share unavailable".into())));
    }
    response.data.ok_or(TransportError::EmptyBody)
}

pub fn parse_public_user_shares(body: &[u8]) -> Result<PublicUserShares, TransportError> {
    #[derive(serde::Deserialize)]
    struct SharesResponse {
        success: bool,
        data: Option<PublicUserShares>,
        error: Option<String>,
    }
    let response: SharesResponse = serde_json::from_slice(body)?;
    if !response.success {
        return Err(TransportError::Unavailable(response.error.unwrap_or_else(|| "Share unavailable".into())));
    }
    response.data.ok_or(TransportError::EmptyBody)
}

pub fn share_quota_url(base_url: &str) -> String {
    format!("{}/api/v1/share/quota", trim_base_url(base_url))
}

pub fn parse_share_quota(body: &[u8]) -> Result<contracts::share::ShareQuotaSummary, TransportError> {
    #[derive(serde::Deserialize)]
    struct QuotaResponse {
        success: Option<bool>,
        data: Option<contracts::share::ShareQuotaSummary>,
    }
    if let Ok(resp) = serde_json::from_slice::<QuotaResponse>(body) {
        if resp.success == Some(true) {
            if let Some(data) = resp.data {
                return Ok(data);
            }
        }
    }
    serde_json::from_slice(body).map_err(TransportError::from)
}
