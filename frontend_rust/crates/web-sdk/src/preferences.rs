use crate::conversation_api::trim_base_url;
use crate::transport::TransportError;

/// 复用共享契约类型，保证 GET→改字段→PUT 往返不丢服务端字段
/// （workspace_notes / workspace_drafts / pinned / agent_memory 等）。
pub use contracts::preferences::{
    DashboardPreferences, NotificationPreferences, UserPreferences,
};

pub fn preferences_url(base_url: &str) -> String {
    format!("{}/api/auth/preferences", trim_base_url(base_url))
}

pub fn parse_preferences(body: &[u8]) -> Result<UserPreferences, TransportError> {
    serde_json::from_slice(body).map_err(TransportError::from)
}
