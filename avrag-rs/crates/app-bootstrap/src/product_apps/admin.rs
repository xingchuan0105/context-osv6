//! Product App — Admin API keys (ADR-0007).

use app_core::StorageContext;
use avrag_storage_pg::PgAppRepository;
use common::AppError;
use contracts::auth_runtime::AuthContext;
use std::sync::Arc;

use super::WorkspaceApiKeyAuth;

pub struct AdminApp<'a> {
    pub(crate) admin: &'a app_admin::AdminContext,
    pub(crate) auth: &'a AuthContext,
    pub(crate) storage: &'a StorageContext,
    pub(crate) postgres: Option<Arc<PgAppRepository>>,
}

impl<'a> AdminApp<'a> {
    pub async fn validate_workspace_api_key(
        &self,
        plaintext_key: &str,
    ) -> Result<Option<WorkspaceApiKeyAuth>, AppError> {
        if let Some(repo) = self.postgres.as_ref() {
            let validated = repo
                .auth()
                .validate_api_key(plaintext_key)
                .await
                .map_err(crate::pg_error::map_pg_error)?;
            return Ok(validated.map(|key| WorkspaceApiKeyAuth {
                key_id: key.id,
                owner_user_id: key.owner_user_id,
                workspace_id: key.workspace_id,
                permissions: key.permissions,
                rate_limit_rpm: key.rate_limit_rpm,
            }));
        }

        Ok(self
            .admin
            .validate_api_key(self.storage, plaintext_key)
            .await?
            .map(|record| WorkspaceApiKeyAuth {
                key_id: record.id,
                owner_user_id: record.owner_user_id,
                workspace_id: record.workspace_id,
                permissions: record.permissions,
                rate_limit_rpm: record.rate_limit_rpm,
            }))
    }

    pub async fn list_api_keys(
        &self,
        workspace_id: &str,
    ) -> Result<Vec<common::ApiKeyRow>, common::AppError> {
        self.admin
            .list_api_keys(self.auth, self.storage, workspace_id)
            .await
    }

    pub async fn create_api_key(
        &self,
        workspace_id: &str,
        req: common::CreateApiKeyRequest,
    ) -> Result<common::CreateApiKeyResponse, common::AppError> {
        self.admin
            .create_api_key(self.auth, self.storage, workspace_id, req)
            .await
    }

    pub async fn list_account_api_keys(&self) -> Result<Vec<common::ApiKeyRow>, common::AppError> {
        self.admin
            .list_account_api_keys(self.auth, self.storage)
            .await
    }

    pub async fn create_account_api_key(
        &self,
        req: common::CreateApiKeyRequest,
    ) -> Result<common::CreateApiKeyResponse, common::AppError> {
        self.admin
            .create_account_api_key(self.auth, self.storage, req)
            .await
    }

    pub async fn revoke_account_api_key(
        &self,
        key_id: &str,
    ) -> Result<common::StatusOnlyResponse, common::AppError> {
        self.admin
            .revoke_account_api_key(self.auth, self.storage, key_id)
            .await
    }

    pub async fn revoke_api_key(
        &self,
        workspace_id: &str,
        key_id: &str,
    ) -> Result<common::StatusOnlyResponse, common::AppError> {
        self.admin
            .revoke_api_key(self.auth, self.storage, workspace_id, key_id)
            .await
    }

    pub async fn list_notifications(
        &self,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<common::NotificationRow>, common::AppError> {
        self.admin
            .list_notifications(self.auth, self.storage, limit, offset)
            .await
    }

    pub async fn mark_notification_read(
        &self,
        notification_id: &str,
    ) -> Result<common::StatusOnlyResponse, common::AppError> {
        self.admin
            .mark_notification_read(self.auth, self.storage, notification_id)
            .await
    }

    pub async fn mark_all_notifications_read(
        &self,
    ) -> Result<common::StatusOnlyResponse, common::AppError> {
        self.admin
            .mark_all_notifications_read(self.auth, self.storage)
            .await
    }

    /// D-FB: user submits feedback; admin lists the inbox.
    pub async fn submit_feedback(
        &self,
        kind: &str,
        message: &str,
        page_url: &str,
        locale: &str,
        app_version: &str,
    ) -> Result<common::FeedbackRow, common::AppError> {
        self.admin
            .submit_feedback(
                self.auth,
                self.storage,
                kind,
                message,
                page_url,
                locale,
                app_version,
            )
            .await
    }

    pub async fn list_feedback(
        &self,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<common::FeedbackRow>, common::AppError> {
        self.admin
            .list_feedback(self.auth, self.storage, limit, offset)
            .await
    }
}
