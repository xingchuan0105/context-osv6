use std::sync::Arc;

use crate::domain_row_convert::{
    document_deletion_outcome, document_scope_state, document_task_seed,
    document_upload_mutation_outcome, document_upload_queue_outcome, local_dir_binding,
    local_dir_binding_row, local_source_binding, local_source_binding_row,
};
use crate::pg_error::map_pg_error;
use app_core::{
    DocumentStorePort, domain_rows::DocumentDeletionOutcome, domain_rows::DocumentScopeState,
    domain_rows::DocumentTaskSeed, domain_rows::DocumentUploadMutationOutcome,
    domain_rows::DocumentUploadQueueOutcome, domain_rows::LocalDirBinding,
    domain_rows::LocalSourceBinding,
};
use async_trait::async_trait;
use avrag_storage_pg::PgAppRepository;
use common::{AppError, Document, DocumentContentResponse, ParsedPreviewResponse, SourceRow};
use contracts::auth_runtime::AuthContext;
use contracts::documents::DocumentStatus;
use contracts::workspaces::Workspace;
use ingestion_types::{AuditRecord, IngestionTask};
use uuid::Uuid;

pub struct PgDocumentStoreAdapter {
    repo: Arc<PgAppRepository>,
}

impl PgDocumentStoreAdapter {
    pub fn new(repo: Arc<PgAppRepository>) -> Self {
        Self { repo }
    }
}

#[async_trait]
impl DocumentStorePort for PgDocumentStoreAdapter {
    async fn list_workspaces(&self, auth: &AuthContext) -> Result<Vec<Workspace>, AppError> {
        self.repo.list_workspaces(auth).await.map_err(map_pg_error)
    }

    async fn get_workspace(
        &self,
        auth: &AuthContext,
        workspace_id: Uuid,
    ) -> Result<Option<Workspace>, AppError> {
        self.repo
            .bootstrap()
            .get_workspace(auth, workspace_id)
            .await
            .map_err(map_pg_error)
    }

    async fn create_workspace(
        &self,
        auth: &AuthContext,
        name: &str,
        description: &str,
    ) -> Result<Workspace, AppError> {
        self.repo
            .bootstrap()
            .create_workspace(auth, name, description)
            .await
            .map_err(map_pg_error)
    }

    async fn update_workspace(
        &self,
        auth: &AuthContext,
        workspace_id: Uuid,
        name: Option<&str>,
        description: Option<&str>,
    ) -> Result<Option<Workspace>, AppError> {
        let current = self
            .repo
            .bootstrap()
            .get_workspace(auth, workspace_id)
            .await
            .map_err(map_pg_error)?;
        let Some(notebook) = current else {
            return Ok(None);
        };
        let name = name.unwrap_or(notebook.name.as_str());
        let description = description.unwrap_or(notebook.description.as_str());
        self.repo
            .bootstrap()
            .update_workspace(auth, workspace_id, name, description)
            .await
            .map_err(map_pg_error)
    }

    async fn claim_workspace_title(
        &self,
        auth: &AuthContext,
        workspace_id: Uuid,
        title: &str,
    ) -> Result<bool, AppError> {
        self.repo
            .bootstrap()
            .claim_workspace_title(auth, workspace_id, title)
            .await
            .map_err(map_pg_error)
    }

    async fn delete_workspace(
        &self,
        auth: &AuthContext,
        workspace_id: Uuid,
    ) -> Result<bool, AppError> {
        self.repo
            .bootstrap()
            .delete_workspace(auth, workspace_id)
            .await
            .map_err(map_pg_error)
    }

    async fn get_document_scope_states(
        &self,
        auth: &AuthContext,
        document_ids: &[Uuid],
    ) -> Result<Vec<DocumentScopeState>, AppError> {
        self.repo
            .chunks()
            .get_document_scope_states(auth, document_ids)
            .await
            .map_err(map_pg_error)
            .map(|rows| rows.into_iter().map(document_scope_state).collect())
    }

    async fn document_facet_labels(
        &self,
        auth: &AuthContext,
        document_ids: &[Uuid],
    ) -> Result<Vec<app_core::domain_rows::DocumentFacetLabelRow>, AppError> {
        self.repo
            .chunks()
            .document_facet_labels(auth, document_ids)
            .await
            .map_err(map_pg_error)
            .map(|rows| {
                rows.into_iter()
                    .map(crate::domain_row_convert::document_facet_label_row)
                    .collect()
            })
    }

    async fn workspace_source_groups(
        &self,
        auth: &AuthContext,
        workspace_id: Uuid,
    ) -> Result<Option<serde_json::Value>, AppError> {
        self.repo
            .bootstrap()
            .workspace_source_groups(auth, workspace_id)
            .await
            .map_err(map_pg_error)
    }

    async fn save_workspace_source_groups(
        &self,
        auth: &AuthContext,
        workspace_id: Uuid,
        groups: Option<&serde_json::Value>,
    ) -> Result<(), AppError> {
        let wrote = self
            .repo
            .bootstrap()
            .save_workspace_source_groups(auth, workspace_id, groups)
            .await
            .map_err(map_pg_error)?;
        if !wrote {
            return Err(AppError::not_found("workspace_not_found", "workspace not found"));
        }
        Ok(())
    }

    async fn list_sources(
        &self,
        auth: &AuthContext,
        workspace_id: Option<Uuid>,
    ) -> Result<Vec<SourceRow>, AppError> {
        self.repo
            .chunks()
            .list_sources(auth, workspace_id)
            .await
            .map_err(map_pg_error)
    }

    async fn list_documents(
        &self,
        auth: &AuthContext,
        workspace_id: Option<Uuid>,
        document_id: Option<Uuid>,
    ) -> Result<Vec<Document>, AppError> {
        self.repo
            .list_documents(auth, workspace_id, document_id)
            .await
            .map_err(map_pg_error)
    }

    async fn create_document(
        &self,
        auth: &AuthContext,
        workspace_id: Uuid,
        filename: &str,
        file_size: u64,
        mime_type: &str,
        origin: &str,
    ) -> Result<Document, AppError> {
        self.repo
            .bootstrap()
            .create_document(auth, workspace_id, filename, file_size, mime_type, origin)
            .await
            .map_err(map_pg_error)
    }

    async fn upsert_published_document(
        &self,
        auth: &AuthContext,
        input: app_core::PublishedDocumentUpsert,
    ) -> Result<Document, AppError> {
        self.repo
            .bootstrap()
            .upsert_published_document(
                auth,
                input.document_id,
                input.workspace_id,
                &input.filename,
                &input.mime_type,
                input.chunk_count,
            )
            .await
            .map_err(|error| match error {
                avrag_storage_pg::PgStorageError::NotFound(message)
                    if message.contains("another owner") =>
                {
                    AppError::conflict("publish_document_conflict", message)
                }
                other => map_pg_error(other),
            })
    }

    async fn get_document_task_seed(
        &self,
        auth: &AuthContext,
        document_id: Uuid,
    ) -> Result<Option<DocumentTaskSeed>, AppError> {
        self.repo
            .bootstrap()
            .get_document_task_seed(auth, document_id)
            .await
            .map_err(map_pg_error)
            .map(|seed| seed.map(document_task_seed))
    }

    async fn set_document_status(
        &self,
        auth: &AuthContext,
        document_id: Uuid,
        status: DocumentStatus,
    ) -> Result<bool, AppError> {
        self.repo
            .documents()
            .set_document_status(auth, document_id, status)
            .await
            .map_err(map_pg_error)
    }

    async fn set_document_upload_invalid(
        &self,
        auth: &AuthContext,
        document_id: Uuid,
        detail: &str,
    ) -> Result<DocumentUploadMutationOutcome, AppError> {
        self.repo
            .documents()
            .set_document_upload_invalid(auth, document_id, detail)
            .await
            .map_err(map_pg_error)
            .map(document_upload_mutation_outcome)
    }

    async fn queue_validated_document_upload(
        &self,
        auth: &AuthContext,
        document_id: Uuid,
        size_bytes: u64,
        sha256_hex: Option<&str>,
        task: &IngestionTask,
    ) -> Result<DocumentUploadQueueOutcome, AppError> {
        self.repo
            .ingestion_queue()
            .queue_validated_document_upload(auth, document_id, size_bytes, sha256_hex, task)
            .await
            .map_err(map_pg_error)
            .map(document_upload_queue_outcome)
    }

    async fn delete_document_if_unbound(
        &self,
        auth: &AuthContext,
        document_id: Uuid,
    ) -> Result<bool, AppError> {
        self.repo
            .documents()
            .delete_document_if_unbound(auth, document_id)
            .await
            .map_err(map_pg_error)
    }

    async fn completed_workspace_binding_versions(
        &self,
        auth: &AuthContext,
        workspace_id: Uuid,
    ) -> Result<Vec<app_core::WorkspaceBindingVersion>, AppError> {
        self.repo
            .bootstrap()
            .completed_workspace_binding_versions(auth, workspace_id)
            .await
            .map(|versions| {
                versions
                    .into_iter()
                    .map(|version| app_core::WorkspaceBindingVersion {
                        binding_id: version.binding_id,
                        artifact_id: version.artifact_id,
                        parse_version: version.parse_version,
                    })
                    .collect()
            })
            .map_err(map_pg_error)
    }

    async fn create_session_document(
        &self,
        auth: &AuthContext,
        conversation_id: Uuid,
        filename: &str,
        file_size: u64,
        mime_type: &str,
    ) -> Result<Document, AppError> {
        self.repo
            .bootstrap()
            .create_session_document(auth, conversation_id, filename, file_size, mime_type)
            .await
            .map_err(map_pg_error)
    }

    async fn list_session_files(
        &self,
        auth: &AuthContext,
        conversation_id: Uuid,
    ) -> Result<Vec<contracts::documents::SessionFileRow>, AppError> {
        self.repo
            .bootstrap()
            .list_session_files(auth, conversation_id)
            .await
            .map_err(map_pg_error)
    }

    async fn delete_session_file_binding(
        &self,
        auth: &AuthContext,
        conversation_id: Uuid,
        binding_id: Uuid,
    ) -> Result<Option<String>, AppError> {
        self.repo
            .bootstrap()
            .delete_session_file_binding(auth, conversation_id, binding_id)
            .await
            .map_err(map_pg_error)
    }

    async fn update_document(
        &self,
        auth: &AuthContext,
        document_id: Uuid,
        filename: Option<&str>,
        status: Option<DocumentStatus>,
    ) -> Result<bool, AppError> {
        self.repo
            .documents()
            .update_document(auth, document_id, filename, status)
            .await
            .map_err(map_pg_error)
    }

    async fn delete_document(
        &self,
        auth: &AuthContext,
        document_id: Uuid,
    ) -> Result<DocumentDeletionOutcome, AppError> {
        self.repo
            .documents()
            .delete_document(auth, document_id)
            .await
            .map_err(map_pg_error)
            .map(document_deletion_outcome)
    }

    async fn get_document_content(
        &self,
        auth: &AuthContext,
        document_id: Uuid,
    ) -> Result<Option<DocumentContentResponse>, AppError> {
        self.repo
            .chunks()
            .get_document_content(auth, document_id)
            .await
            .map_err(map_pg_error)
    }

    async fn get_parsed_preview(
        &self,
        auth: &AuthContext,
        document_id: Uuid,
        cursor: Option<&str>,
        limit: usize,
    ) -> Result<ParsedPreviewResponse, AppError> {
        let cursor_offset = cursor
            .and_then(|value| value.parse::<usize>().ok())
            .unwrap_or(0);
        self.repo
            .chunks()
            .get_parsed_preview(auth, document_id, cursor_offset, limit)
            .await
            .map_err(map_pg_error)?
            .ok_or_else(|| AppError::not_found("document_not_found", "document not found"))
    }

    async fn list_local_source_bindings(
        &self,
        auth: &AuthContext,
        workspace_id: Uuid,
    ) -> Result<Vec<LocalSourceBinding>, AppError> {
        let rows = self
            .repo
            .local_sources()
            .list_bindings(auth, workspace_id)
            .await
            .map_err(map_pg_error)?;
        Ok(rows.into_iter().map(local_source_binding).collect())
    }

    async fn upsert_local_source_binding(
        &self,
        auth: &AuthContext,
        binding: &LocalSourceBinding,
    ) -> Result<(), AppError> {
        self.repo
            .local_sources()
            .upsert_binding(auth, &local_source_binding_row(binding))
            .await
            .map_err(map_pg_error)
    }

    async fn update_local_source_fingerprint(
        &self,
        auth: &AuthContext,
        document_id: Uuid,
        mtime_ns: i64,
        size_bytes: i64,
        sha256_hex: Option<&str>,
        scanned_at_ns: i64,
    ) -> Result<bool, AppError> {
        self.repo
            .local_sources()
            .update_fingerprint(auth, document_id, mtime_ns, size_bytes, sha256_hex, scanned_at_ns)
            .await
            .map_err(map_pg_error)
    }

    async fn delete_local_source_binding(
        &self,
        auth: &AuthContext,
        document_id: Uuid,
    ) -> Result<(), AppError> {
        self.repo
            .local_sources()
            .delete_binding(auth, document_id)
            .await
            .map_err(map_pg_error)
    }

    async fn find_local_source_binding_by_path(
        &self,
        auth: &AuthContext,
        path: &str,
    ) -> Result<Option<LocalSourceBinding>, AppError> {
        self.repo
            .local_sources()
            .find_binding_by_path(auth, path)
            .await
            .map(|row| row.map(local_source_binding))
            .map_err(map_pg_error)
    }

    async fn list_local_dir_bindings(
        &self,
        auth: &AuthContext,
        workspace_id: Uuid,
    ) -> Result<Vec<LocalDirBinding>, AppError> {
        let rows = self
            .repo
            .local_sources()
            .list_dir_bindings(auth, workspace_id)
            .await
            .map_err(map_pg_error)?;
        Ok(rows.into_iter().map(local_dir_binding).collect())
    }

    async fn upsert_local_dir_binding(
        &self,
        auth: &AuthContext,
        binding: &LocalDirBinding,
    ) -> Result<(), AppError> {
        self.repo
            .local_sources()
            .upsert_dir_binding(auth, &local_dir_binding_row(binding))
            .await
            .map_err(map_pg_error)
    }

    async fn delete_local_dir_binding(
        &self,
        auth: &AuthContext,
        workspace_id: Uuid,
        path: &str,
    ) -> Result<(), AppError> {
        self.repo
            .local_sources()
            .delete_dir_binding(auth, workspace_id, path)
            .await
            .map_err(map_pg_error)
    }

    async fn enqueue_ingestion_task(&self, task: &IngestionTask) -> Result<bool, AppError> {
        self.repo
            .ingestion_queue()
            .enqueue_ingestion_task(task)
            .await
            .map_err(map_pg_error)
    }

    async fn append_audit_record(&self, record: &AuditRecord) -> Result<(), AppError> {
        self.repo
            .audit()
            .append_audit_record(record)
            .await
            .map_err(map_pg_error)
    }
}
