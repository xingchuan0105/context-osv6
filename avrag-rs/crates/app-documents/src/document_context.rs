use app_core::{DocumentScopeValidator, DocumentStorePort, ObjectStoreConfig, StorageContext};
use async_trait::async_trait;
use common::AppError;
use contracts::auth_runtime::AuthContext;
use contracts::documents::DocumentStatus;
use std::sync::Arc;
use uuid::Uuid;

#[derive(Clone, Default)]
pub struct DocumentContext {
    /// ADR-0015: local-path binding gate — off unless the deployment opted in
    /// (`AVRAG_LOCAL_SOURCES_ENABLED`). Default keeps cloud safe: path ingest
    /// reads the host filesystem.
    local_sources_enabled: bool,
}

pub(crate) fn require_document_store(
    storage: &StorageContext,
) -> Result<Arc<dyn DocumentStorePort>, AppError> {
    storage.document_store().ok_or_else(|| {
        AppError::internal("document store port is required (wire MemoryDocumentStore or Pg adapter at bootstrap)")
    })
}

impl DocumentContext {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_local_sources_enabled(mut self, enabled: bool) -> Self {
        self.local_sources_enabled = enabled;
        self
    }

    pub fn local_sources_enabled(&self) -> bool {
        self.local_sources_enabled
    }

    pub(crate) fn ensure_local_sources_enabled(&self) -> Result<(), AppError> {
        if self.local_sources_enabled {
            Ok(())
        } else {
            Err(AppError::forbidden(
                "local_sources_disabled",
                "local sources require a self-hosted deployment (AVRAG_LOCAL_SOURCES_ENABLED)",
            ))
        }
    }

    pub async fn resolve_citation_asset_url(
        &self,
        objects: &ObjectStoreConfig,
        asset: &app_core::DocumentAssetRow,
    ) -> Option<String> {
        objects.resolve_citation_asset_url(asset).await
    }

    /// Workspace-bound completed artifacts with binding + parse version facts
    /// (chat-first W2d snapshot; scope truth is the binding tables).
    pub async fn completed_workspace_binding_versions(
        &self,
        auth: &AuthContext,
        storage: &StorageContext,
        workspace_id: &str,
    ) -> Result<Vec<app_core::WorkspaceBindingVersion>, AppError> {
        let workspace_uuid = Uuid::parse_str(workspace_id)
            .map_err(|_| AppError::not_found("workspace_not_found", "workspace not found"))?;
        let store = require_document_store(storage)?;
        store
            .completed_workspace_binding_versions(auth, workspace_uuid)
            .await
    }

    /// ADR-0012 §4 stage-document node: persist synthesized analysis as an
    /// ordinary workspace document marked `origin=dag_stage` and enqueue the
    /// standard §2 pipeline (chunk + lexical index + Jev facet compile), so DAG
    /// output re-enters the retrieval surface with the same rights as uploads.
    pub async fn stage_document(
        &self,
        auth: &AuthContext,
        store: &Arc<dyn DocumentStorePort>,
        objects: &Arc<dyn app_core::ObjectStorePort>,
        workspace_id: Uuid,
        title: &str,
        markdown: &str,
    ) -> Result<common::Document, AppError> {
        let title = title.trim();
        if title.is_empty() {
            return Err(AppError::validation(
                "title_required",
                "stage document title is required",
            ));
        }
        if markdown.trim().is_empty() {
            return Err(AppError::validation(
                "content_required",
                "stage document body is required",
            ));
        }
        let mut filename = crate::helpers::sanitize_filename(title);
        if filename.len() > 80 {
            filename.truncate(80);
        }
        filename.push_str(".md");
        let body = markdown.as_bytes().to_vec();
        let document = store
            .create_document(
                auth,
                workspace_id,
                &filename,
                body.len() as u64,
                "text/markdown",
                "dag_stage",
            )
            .await?;
        let document_id = app_core::parse_uuid_or_app_error(
            &document.id,
            "document_not_found",
            "document not found",
        )?;
        let seed = store
            .get_document_task_seed(auth, document_id)
            .await?
            .ok_or_else(|| AppError::not_found("document_not_found", "document not found"))?;
        objects
            .put(&seed.object_path, &body)
            .await
            .map_err(|error| AppError::internal(error.to_string()))?;
        let task = ingestion::build_ingest_task(
            seed.owner_user_id.clone(),
            seed.workspace_id.clone(),
            seed.document_id.clone(),
            Some(app_core::current_user_id(auth)),
            ingestion::IngestDocumentPayload {
                source_uri: format!("object://{}", seed.object_path),
                object_path: seed.object_path.clone(),
                mime_type: seed.mime_type.clone(),
                filename: seed.filename.clone(),
                file_size: body.len() as u64,
            },
        );
        let queue_outcome = store
            .queue_validated_document_upload(auth, document_id, body.len() as u64, None, &task)
            .await?;
        crate::helpers::handle_upload_queue_outcome(queue_outcome)?;
        store
            .append_audit_record(&ingestion::task_audit(
                &task,
                ingestion::AuditAction::TaskEnqueued,
                serde_json::json!({
                    "kind": task.kind,
                    "document_id": task.document_id,
                    "object_path": seed.object_path,
                    "origin": "dag_stage",
                }),
            ))
            .await?;
        Ok(document)
    }

    /// Completed document ids in a workspace, used as the RAG enforcement scope.
    ///
    /// Fail-closed: a missing/errored document store surfaces as an error rather than
    /// an empty scope (an empty scope means "no enforcement / org-wide" upstream).
    pub async fn completed_workspace_doc_ids(
        &self,
        auth: &AuthContext,
        storage: &StorageContext,
        workspace_id: &str,
    ) -> Result<Vec<String>, AppError> {
        let workspace_uuid = Uuid::parse_str(workspace_id)
            .map_err(|_| AppError::not_found("workspace_not_found", "workspace not found"))?;
        let store = require_document_store(storage)?;
        let documents = store
            .list_documents(auth, Some(workspace_uuid), None)
            .await?;
        Ok(documents
            .into_iter()
            .filter(|document| matches!(document.status, DocumentStatus::Completed))
            .map(|document| document.id)
            .collect())
    }
}

#[async_trait]
impl DocumentScopeValidator for DocumentContext {
    async fn validate_document_scope(
        &self,
        auth: &AuthContext,
        storage: &StorageContext,
        workspace_id: &str,
        document_ids: &[String],
    ) -> Result<(), AppError> {
        if document_ids.is_empty() {
            return Ok(());
        }
        let notebook_uuid = Uuid::parse_str(workspace_id)
            .map_err(|_| AppError::not_found("workspace_not_found", "workspace not found"))?;

        let store = require_document_store(storage)?;
        for document_id in document_ids {
            let document_uuid = Uuid::parse_str(document_id).map_err(|_| {
                AppError::validation(
                    "invalid_document_scope",
                    format!("document scope contains an invalid document id: {document_id}"),
                )
            })?;
            // Scope truth is the typed workspace binding, not a column on the artifact.
            let bound = store
                .list_documents(auth, Some(notebook_uuid), Some(document_uuid))
                .await?;
            if bound.is_empty() {
                return Err(AppError::validation(
                    "invalid_document_scope",
                    format!("document {document_id} is not in notebook {workspace_id}"),
                ));
            }
        }
        Ok(())
    }
}

pub type PgDocumentScopeValidator = DocumentContext;
pub type DocumentService = DocumentContext;
