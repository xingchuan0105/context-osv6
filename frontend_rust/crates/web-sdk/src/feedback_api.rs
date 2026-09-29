use crate::conversation_api::trim_base_url;
use crate::transport::TransportError;
use serde::{Deserialize, Serialize};

pub fn feedback_url(base_url: &str) -> String {
    format!("{}/api/v1/feedback", trim_base_url(base_url))
}

pub fn admin_feedback_url(base_url: &str) -> String {
    format!("{}/api/v1/admin/feedback", trim_base_url(base_url))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeedbackRow {
    pub id: String,
    pub owner_user_id: String,
    pub user_id: String,
    pub kind: String,
    pub message: String,
    #[serde(default)]
    pub page_url: String,
    #[serde(default)]
    pub locale: String,
    #[serde(default)]
    pub app_version: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeedbackListResponse {
    pub feedback: Vec<FeedbackRow>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SubmitUserFeedbackRequest<'a> {
    pub kind: &'a str,
    pub message: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_url: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_version: Option<&'a str>,
}

pub fn parse_feedback_row(bytes: &[u8]) -> Result<FeedbackRow, TransportError> {
    serde_json::from_slice(bytes).map_err(TransportError::from)
}

pub fn parse_feedback_list(bytes: &[u8]) -> Result<FeedbackListResponse, TransportError> {
    serde_json::from_slice(bytes).map_err(TransportError::from)
}
