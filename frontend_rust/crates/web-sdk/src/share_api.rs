use crate::conversation_api::{encode_path_segment, trim_base_url};
use crate::transport::TransportError;
use contracts::share::{
    AccessLogsResponse, MembersResponse, PublicUserShares, ShareAnalyticsResponse, ShareSettings,
    ShareTokenResponse, SharedWorkspacePayload,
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

pub fn parse_share_settings(body: &[u8]) -> Result<ShareSettings, TransportError> {
    serde_json::from_slice(body).map_err(TransportError::from)
}

pub fn parse_share_analytics(body: &[u8]) -> Result<ShareAnalyticsResponse, TransportError> {
    serde_json::from_slice(body).map_err(TransportError::from)
}

pub fn parse_access_logs(body: &[u8]) -> Result<AccessLogsResponse, TransportError> {
    serde_json::from_slice(body).map_err(TransportError::from)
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
