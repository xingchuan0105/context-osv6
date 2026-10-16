//! Product App — Workspace (ADR-0007).

use app_core::{AnalyticsServiceCtx, StorageContext};
use contracts::auth_runtime::AuthContext;
use futures::Stream;

pub struct WorkspaceApp<'a> {
    pub(crate) docs: &'a app_documents::DocumentContext,
    pub(crate) auth: &'a AuthContext,
    pub(crate) storage: &'a StorageContext,
    pub(crate) billing: &'a app_billing::BillingContext,
    pub(crate) analytics: &'a AnalyticsServiceCtx,
    pub(crate) publish: &'a super::WorkspacePublishRuntime,
    /// Flash-nonthinking lane for workspace-side one-shot calls (source grouping).
    pub(crate) quick_chat_llm: Option<&'a avrag_llm::LlmClient>,
}

impl<'a> WorkspaceApp<'a> {
    pub async fn parse_turn_attachment(
        &self,
        filename: &str,
        mime_type: &str,
        bytes: &[u8],
    ) -> Result<contracts::chat::TurnAttachment, common::AppError> {
        self.docs.parse_turn_attachment(self.auth, self.billing, filename, mime_type, bytes).await
    }

    pub async fn list_workspaces(&self) -> Vec<contracts::workspaces::Workspace> {
        self.docs.list_workspaces(self.auth, self.storage).await
    }

    pub async fn get_workspace(
        &self,
        workspace_id: &str,
    ) -> Option<contracts::workspaces::Workspace> {
        self.docs
            .get_workspace(self.auth, self.storage, workspace_id)
            .await
    }

    pub async fn create_workspace(
        &self,
        req: common::CreateWorkspaceRequest,
    ) -> Result<contracts::workspaces::Workspace, common::AppError> {
        self.docs
            .create_workspace(self.auth, self.storage, self.analytics, req)
            .await
    }

    pub async fn update_workspace(
        &self,
        workspace_id: &str,
        req: common::UpdateWorkspaceRequest,
    ) -> Result<contracts::workspaces::Workspace, common::AppError> {
        self.docs
            .update_workspace(self.auth, self.storage, workspace_id, req)
            .await
    }

    pub async fn delete_workspace(
        &self,
        workspace_id: &str,
    ) -> Result<common::StatusOnlyResponse, common::AppError> {
        self.docs
            .delete_workspace(self.auth, self.storage, workspace_id)
            .await
    }

    pub async fn list_documents(
        &self,
        workspace_id: Option<&str>,
        document_id: Option<&str>,
    ) -> Vec<common::Document> {
        self.docs
            .list_documents(self.auth, self.storage, workspace_id, document_id)
            .await
    }

    pub async fn create_document_upload(
        &self,
        workspace_id: &str,
        req: common::CreateDocumentRequest,
    ) -> Result<contracts::documents::CreateDocumentUploadResponse, common::AppError> {
        self.docs
            .create_document_upload(
                self.auth,
                self.storage,
                self.billing,
                self.analytics,
                workspace_id,
                req,
            )
            .await
    }

    pub async fn put_uploaded_document(
        &self,
        document_id: &str,
        body: Vec<u8>,
    ) -> Result<common::StatusOnlyResponse, common::AppError> {
        self.docs
            .put_uploaded_document(self.auth, self.storage, document_id, body)
            .await
    }

    pub async fn put_uploaded_document_stream<S, E>(
        &self,
        document_id: &str,
        stream: S,
    ) -> Result<common::StatusOnlyResponse, common::AppError>
    where
        S: Stream<Item = std::result::Result<bytes::Bytes, E>> + Send + Sync + Unpin + 'static,
        E: std::error::Error + Send + Sync + 'static,
    {
        self.docs
            .put_uploaded_document_stream(self.auth, self.storage, document_id, stream)
            .await
    }

    pub async fn complete_document_upload(
        &self,
        document_id: &str,
    ) -> Result<common::StatusOnlyResponse, common::AppError> {
        self.docs
            .complete_document_upload(self.auth, self.storage, self.analytics, document_id)
            .await
    }

    pub async fn transition_document_status(
        &self,
        document_id: &str,
        status: contracts::documents::DocumentStatus,
    ) -> Result<(), common::AppError> {
        self.docs
            .transition_document_status(self.auth, self.storage, document_id, status)
            .await
    }

    pub async fn simulate_ingestion(&self, document_id: String) {
        self.docs
            .simulate_ingestion(self.auth, self.storage, document_id)
            .await
    }

    pub async fn update_document(
        &self,
        document_id: &str,
        req: common::UpdateDocumentRequest,
    ) -> Result<common::StatusOnlyResponse, common::AppError> {
        self.docs
            .update_document(self.auth, self.storage, document_id, req)
            .await
    }

    pub async fn delete_document(
        &self,
        document_id: &str,
    ) -> Result<common::StatusOnlyResponse, common::AppError> {
        self.docs
            .delete_document(self.auth, self.storage, document_id)
            .await
    }

    pub async fn reindex_document(
        &self,
        document_id: &str,
    ) -> Result<common::StatusOnlyResponse, common::AppError> {
        self.docs
            .reindex_document(self.auth, self.storage, self.analytics, document_id)
            .await
    }

    pub async fn get_document_content(
        &self,
        document_id: &str,
    ) -> Result<common::DocumentContentResponse, common::AppError> {
        self.docs
            .get_document_content(self.auth, self.storage, document_id)
            .await
    }

    pub async fn get_parsed_preview(
        &self,
        document_id: &str,
        cursor: usize,
        limit: usize,
    ) -> Result<common::ParsedPreviewResponse, common::AppError> {
        self.docs
            .get_parsed_preview(self.auth, self.storage, document_id, cursor, limit)
            .await
    }

    pub async fn add_url_source(
        &self,
        workspace_id: &str,
        req: common::AddUrlSourceRequest,
    ) -> Result<contracts::documents::CreateDocumentUploadResponse, common::AppError> {
        self.docs
            .add_url_source(
                self.auth,
                self.storage,
                self.billing,
                self.analytics,
                workspace_id,
                req,
            )
            .await
    }

    pub async fn list_sources(&self, workspace_id: Option<&str>) -> Vec<common::SourceRow> {
        self.docs
            .list_sources(self.auth, self.storage, workspace_id)
            .await
    }

    /// ADR-0015 §2: bind a local file path to a fresh workspace document.
    /// Gated by `AVRAG_LOCAL_SOURCES_ENABLED` — self-hosted/local-MCP only.
    pub async fn add_local_source(
        &self,
        workspace_id: &str,
        path: &str,
    ) -> Result<contracts::documents::AddLocalSourceResponse, common::AppError> {
        self.docs
            .add_local_source(
                self.auth,
                self.storage,
                self.billing,
                self.analytics,
                workspace_id,
                path,
            )
            .await
    }

    /// ADR-0015 §9: mount a directory on the workspace — supported files
    /// register as bound documents; reconcile keeps diffing adds/removals.
    pub async fn add_local_dir(
        &self,
        workspace_id: &str,
        path: &str,
    ) -> Result<contracts::documents::AddLocalDirResponse, common::AppError> {
        self.docs
            .add_local_dir(
                self.auth,
                self.storage,
                self.billing,
                workspace_id,
                path,
            )
            .await
    }

    /// ADR-0015 §4: query-entry freshness reconcile — stat-bound paths, evict
    /// and recompile drifted documents, tombstone missing files. Best-effort.
    pub async fn reconcile_local_sources(
        &self,
        workspace_id: &str,
    ) -> app_core::LocalSourceScanReport {
        self.docs
            .reconcile_local_sources(self.auth, self.storage, self.billing, workspace_id)
            .await
    }

    /// 资料主题分组：doc_facet 标签 → quick-chat lane → 持久化分组。
    pub async fn group_workspace_sources(
        &self,
        workspace_id: &str,
    ) -> Result<contracts::workspaces::SourceGroupsResponse, common::AppError> {
        self.docs
            .group_workspace_sources(
                self.auth,
                self.storage,
                self.billing,
                self.quick_chat_llm,
                workspace_id,
            )
            .await
    }

    pub async fn workspace_source_groups(
        &self,
        workspace_id: &str,
    ) -> Result<contracts::workspaces::SourceGroupsResponse, common::AppError> {
        self.docs
            .load_workspace_source_groups(self.auth, self.storage, workspace_id)
            .await
    }

    pub async fn clear_workspace_source_groups(
        &self,
        workspace_id: &str,
    ) -> Result<common::StatusOnlyResponse, common::AppError> {
        self.docs
            .clear_workspace_source_groups(self.auth, self.storage, workspace_id)
            .await?;
        Ok(common::StatusOnlyResponse {
            status: "ok".to_string(),
        })
    }
}
