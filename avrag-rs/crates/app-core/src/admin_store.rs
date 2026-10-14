use async_trait::async_trait;
use chrono::{DateTime, Utc};
use common::{ApiKeyRow, AppError, CreateApiKeyResponse, FeedbackRow, NotificationRow};
use contracts::auth_runtime::AuthContext;
use uuid::Uuid;

use contracts::auth_runtime::UserId;

use crate::admin_domain::{
    AdminAccountInfo, AdminAuditLogPage, AdminAuditLogQuery, AdminBillingOverview,
    AdminDegradationStatus, AdminFeatureFlagChangeRequest, AdminFeatureFlagEntry,
    AdminRagHealthStatus, AdminUsageStats, AdminUserInfo, AdminWorkerStatus,
};
use crate::domain_rows::UserProfileRow;

#[async_trait]
pub trait AdminStorePort: Send + Sync {
    async fn ensure_admin_access(&self, auth: &AuthContext) -> Result<(), AppError>;

    async fn billing_overview(&self, auth: &AuthContext) -> Result<AdminBillingOverview, AppError>;

    async fn rag_health(&self, auth: &AuthContext) -> Result<AdminRagHealthStatus, AppError>;

    async fn worker_status(&self, auth: &AuthContext) -> Result<AdminWorkerStatus, AppError>;

    async fn degradation_status(
        &self,
        auth: &AuthContext,
    ) -> Result<AdminDegradationStatus, AppError>;

    async fn list_feature_flags(
        &self,
        auth: &AuthContext,
    ) -> Result<Vec<AdminFeatureFlagEntry>, AppError>;

    async fn list_feature_flag_change_requests(
        &self,
        auth: &AuthContext,
        status: Option<&str>,
    ) -> Result<Vec<AdminFeatureFlagChangeRequest>, AppError>;

    async fn create_feature_flag_change_request(
        &self,
        auth: &AuthContext,
        key: &str,
        enabled: bool,
        reason: &str,
    ) -> Result<AdminFeatureFlagChangeRequest, AppError>;

    async fn review_feature_flag_change_request(
        &self,
        auth: &AuthContext,
        request_id: &str,
        approved: bool,
        review_note: Option<&str>,
    ) -> Result<AdminFeatureFlagChangeRequest, AppError>;

    async fn get_user_profile(
        &self,
        auth: &AuthContext,
        user_id: Uuid,
    ) -> Result<Option<UserProfileRow>, AppError>;

    async fn upsert_user_profile(
        &self,
        auth: &AuthContext,
        profile: &UserProfileRow,
    ) -> Result<(), AppError>;

    async fn list_api_keys(
        &self,
        auth: &AuthContext,
        workspace_id: Option<Uuid>,
    ) -> Result<Vec<ApiKeyRow>, AppError>;

    async fn create_api_key(
        &self,
        auth: &AuthContext,
        workspace_id: Option<Uuid>,
        name: &str,
        permissions: &[String],
        rate_limit_rpm: i32,
        expires_at: Option<DateTime<Utc>>,
    ) -> Result<CreateApiKeyResponse, AppError>;

    async fn revoke_api_key(
        &self,
        auth: &AuthContext,
        workspace_id: Option<Uuid>,
        key_id: Uuid,
    ) -> Result<bool, AppError>;

    async fn list_notifications(
        &self,
        auth: &AuthContext,
        user_id: Uuid,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<NotificationRow>, AppError>;

    async fn mark_notification_read(
        &self,
        auth: &AuthContext,
        user_id: Uuid,
        notification_id: Uuid,
    ) -> Result<bool, AppError>;

    /// 该用户全部未读通知一次置读；返回实际标记行数。
    async fn mark_all_notifications_read(
        &self,
        auth: &AuthContext,
        user_id: Uuid,
    ) -> Result<usize, AppError>;

    /// Admin broadcast to all users (in-app). Returns rows created.
    async fn broadcast_notification(
        &self,
        auth: &AuthContext,
        event_type: &str,
        title: &str,
        body: &str,
        data: serde_json::Value,
    ) -> Result<usize, AppError>;

    /// User feedback inbox (D-FB): the signed-in user submits; the row is
    /// owned by that user.
    async fn submit_feedback(
        &self,
        auth: &AuthContext,
        user_id: Uuid,
        kind: &str,
        message: &str,
        page_url: &str,
        locale: &str,
        app_version: &str,
    ) -> Result<FeedbackRow, AppError>;

    /// Admin-only inbox listing, newest first.
    async fn list_feedback(
        &self,
        auth: &AuthContext,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<FeedbackRow>, AppError>;

    async fn list_accounts(
        &self,
        auth: &AuthContext,
        page: usize,
        per_page: usize,
    ) -> Result<Vec<AdminAccountInfo>, AppError>;

    async fn get_account(
        &self,
        auth: &AuthContext,
        owner_user_id: UserId,
    ) -> Result<AdminAccountInfo, AppError>;

    async fn list_users(
        &self,
        auth: &AuthContext,
        owner_user_id: UserId,
    ) -> Result<Vec<AdminUserInfo>, AppError>;

    async fn delete_user(
        &self,
        auth: &AuthContext,
        owner_user_id: UserId,
        user_id: Uuid,
    ) -> Result<(), AppError>;

    async fn get_usage(
        &self,
        auth: &AuthContext,
        owner_user_id: UserId,
        period: &str,
    ) -> Result<AdminUsageStats, AppError>;

    async fn set_account_blocked(
        &self,
        auth: &AuthContext,
        owner_user_id: UserId,
        blocked: bool,
    ) -> Result<(), AppError>;

    async fn list_audit_logs(
        &self,
        auth: &AuthContext,
        query: &AdminAuditLogQuery,
    ) -> Result<AdminAuditLogPage, AppError>;

    async fn export_audit_logs_csv(
        &self,
        auth: &AuthContext,
        query: &AdminAuditLogQuery,
    ) -> Result<String, AppError>;
}
