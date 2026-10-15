use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShareTokenResponse {
    pub share_token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShareSettings {
    pub share_token: String,
    pub access_level: String,
    pub expires_at: Option<String>,
    pub allow_download: bool,
    /// Daily anonymous visitor question cap; 0 = unlimited. Server default is 10.
    #[serde(default = "default_anon_question_limit")]
    pub anon_question_limit: i32,
}

fn default_anon_question_limit() -> i32 {
    10
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SharedKnowledgeBase {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SharedShareInfo {
    pub permission: String,
    pub expires_at: Option<String>,
    #[serde(default)]
    pub allow_download: bool,
    #[serde(default = "default_scope")]
    pub scope: String,
}

fn default_scope() -> String {
    "full".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SharedSource {
    pub id: String,
    pub file_name: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShareOwnerCard {
    pub user_id: Option<String>,
    pub display_name: String,
    pub bio: Option<String>,
    pub contact_url: Option<String>,
    pub avatar_url: Option<String>,
    pub banner_url: Option<String>,
    #[serde(default)]
    pub profile_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SharedWorkspacePayload {
    pub knowledge_base: SharedKnowledgeBase,
    pub share: SharedShareInfo,
    pub sources: Vec<SharedSource>,
    pub owner: Option<ShareOwnerCard>,
}

/// GET /api/public/users/{id}/shares 的单行条目（每行一个工作区）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublicOwnerShareItem {
    pub workspace_id: String,
    pub title: String,
    pub description: Option<String>,
    pub share_token: String,
    pub access_level: String,
    pub allow_download: bool,
    pub source_count: i64,
}

/// GET /api/public/users/{id}/shares 的 data 载荷。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublicUserShares {
    pub owner: ShareOwnerCard,
    pub shares: Vec<PublicOwnerShareItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShareAnalyticsResponse {
    pub total_views: i64,
    pub total_unique_visitors: i64,
    pub views_by_day: std::collections::BTreeMap<String, i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessLogEntry {
    pub id: String,
    pub visitor_id: String,
    pub accessed_at: String,
    pub action: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessLogsResponse {
    pub logs: Vec<AccessLogEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemberRow {
    pub member_id: String,
    pub user_id: String,
    pub email: String,
    pub role: String,
    pub status: String,
    pub invited_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MembersResponse {
    pub members: Vec<MemberRow>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShareQuotaSummary {
    pub used: i64,
    pub max: i32,
    pub plan_id: String,
}
