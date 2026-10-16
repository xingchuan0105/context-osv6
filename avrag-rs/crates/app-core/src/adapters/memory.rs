use crate::ports::workspaces::workspace_store::WorkspaceStore;
use crate::{
    BillingQuotaPort, ConversationBindingRow, DocumentStorePort, MemoryState, WorkspaceBindingRow,
    current_owner_user_id, current_user_id,
    domain_rows::{
        DocumentDeletionOutcome, DocumentFacetLabelRow, DocumentScopeState, DocumentTaskSeed,
        DocumentUploadMutationOutcome, DocumentUploadQueueOutcome, WorkspaceBindingVersion,
    },
};
use async_trait::async_trait;
use common::{
    AppError, CreateWorkspaceRequest, Document, DocumentContentResponse, ParsedPreviewResponse,
    SourceRow, default_owner_user_id, default_user_id, new_id, now_rfc3339,
};
use contracts::auth_runtime::AuthContext;
use contracts::documents::DocumentStatus;
use contracts::workspaces::Workspace;
use ingestion_types::{AuditRecord, IngestionTask};
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

#[derive(Default, Clone)]
pub struct MemoryWorkspaceStore;

#[async_trait]
impl WorkspaceStore for MemoryWorkspaceStore {
    async fn list_workspaces(&self) -> Result<Vec<Workspace>, AppError> {
        Ok(Vec::new())
    }

    async fn create_workspace(&self, req: CreateWorkspaceRequest) -> Result<Workspace, AppError> {
        let now = now_rfc3339();
        Ok(Workspace {
            id: new_id(),
            owner_user_id: default_owner_user_id(),
            owner_id: default_user_id(),
            name: req.name.clone(),
            title: req.name,
            description: req.description,
            created_at: now.clone(),
            updated_at: now.clone(),
            last_active_at: now,
            document_count: 0,
            status_summary: std::collections::HashMap::new(),
            shared: false,
        })
    }
}

#[derive(Clone)]
pub struct MemoryDocumentStore {
    state: Arc<RwLock<MemoryState>>,
}

impl MemoryDocumentStore {
    pub fn new(state: Arc<RwLock<MemoryState>>) -> Self {
        Self { state }
    }
}

/// One zero-binding orphan judgment, shared by every deletion path in this
/// adapter (workspace delete, per-session cascade, explicit unbound GC):
/// mark the artifact `Deleting` iff no workspace and no conversation binding
/// remains. The single fact lives on `state_types::mark_artifact_if_unbound`,
/// shared with `MemoryChatPersistence::delete_session` (review round-7 S3).
use crate::state_types::mark_artifact_if_unbound;

fn org_matches(auth: &AuthContext, candidate: &str) -> bool {
    candidate == current_owner_user_id(auth)
}

fn is_deleting_or_deleted(status: &DocumentStatus) -> bool {
    matches!(status, DocumentStatus::Deleting | DocumentStatus::Deleted)
}

fn upload_status_mutable(status: &DocumentStatus) -> bool {
    matches!(
        status,
        DocumentStatus::Pending | DocumentStatus::UploadInvalid
    )
}

#[async_trait]
impl DocumentStorePort for MemoryDocumentStore {
    async fn list_workspaces(&self, auth: &AuthContext) -> Result<Vec<Workspace>, AppError> {
        let state = self.state.read().await;
        Ok(state
            .workspaces
            .values()
            .filter(|n| org_matches(auth, &n.owner_user_id))
            .cloned()
            .collect())
    }

    async fn get_workspace(
        &self,
        auth: &AuthContext,
        workspace_id: Uuid,
    ) -> Result<Option<Workspace>, AppError> {
        let state = self.state.read().await;
        Ok(state
            .workspaces
            .get(&workspace_id.to_string())
            .filter(|n| org_matches(auth, &n.owner_user_id))
            .cloned())
    }

    async fn create_workspace(
        &self,
        auth: &AuthContext,
        name: &str,
        description: &str,
    ) -> Result<Workspace, AppError> {
        let now = now_rfc3339();
        let notebook = Workspace {
            id: new_id(),
            owner_user_id: current_owner_user_id(auth),
            owner_id: current_user_id(auth),
            name: name.to_string(),
            title: name.to_string(),
            description: description.to_string(),
            document_count: 0,
            status_summary: std::collections::HashMap::new(),
            shared: false,
            created_at: now.clone(),
            updated_at: now.clone(),
            last_active_at: now,
        };
        let mut state = self.state.write().await;
        state
            .workspaces
            .insert(notebook.id.clone(), notebook.clone());
        Ok(notebook)
    }

    async fn update_workspace(
        &self,
        auth: &AuthContext,
        workspace_id: Uuid,
        name: Option<&str>,
        description: Option<&str>,
    ) -> Result<Option<Workspace>, AppError> {
        let mut state = self.state.write().await;
        let key = workspace_id.to_string();
        let notebook = state.workspaces.get_mut(&key);
        let Some(notebook) = notebook else {
            return Ok(None);
        };
        if !org_matches(auth, &notebook.owner_user_id) {
            return Ok(None);
        }
        if let Some(name) = name {
            notebook.name = name.to_string();
            notebook.title = name.to_string();
        }
        if let Some(description) = description {
            notebook.description = description.to_string();
        }
        notebook.updated_at = now_rfc3339();
        Ok(Some(notebook.clone()))
    }

    async fn claim_workspace_title(
        &self,
        auth: &AuthContext,
        workspace_id: Uuid,
        title: &str,
    ) -> Result<bool, AppError> {
        let mut state = self.state.write().await;
        let key = workspace_id.to_string();
        let Some(notebook) = state.workspaces.get_mut(&key) else {
            return Ok(false);
        };
        if !org_matches(auth, &notebook.owner_user_id) || !notebook.title.trim().is_empty() {
            return Ok(false);
        }
        notebook.name = title.to_string();
        notebook.title = title.to_string();
        notebook.updated_at = now_rfc3339();
        Ok(true)
    }

    async fn delete_workspace(
        &self,
        auth: &AuthContext,
        workspace_id: Uuid,
    ) -> Result<bool, AppError> {
        let key = workspace_id.to_string();
        let mut state = self.state.write().await;
        let can_delete = state
            .workspaces
            .get(&key)
            .map(|n| org_matches(auth, &n.owner_user_id))
            .unwrap_or(false);
        if !can_delete {
            return Ok(false);
        }
        state.workspaces.remove(&key);
        // Binding is the scope truth: drop this workspace's bindings; artifacts
        // survive unless they end up with zero bindings of either kind (W2e
        // parity with the PG orphan sweep — memory marks them Deleting inline).
        let orphaned: Vec<String> = state
            .workspace_document_bindings
            .iter()
            .filter(|row| row.workspace_id == key)
            .map(|row| row.artifact_id.clone())
            .collect();
        state
            .workspace_document_bindings
            .retain(|row| row.workspace_id != key);
        for artifact_id in orphaned {
            mark_artifact_if_unbound(&mut state, &artifact_id);
        }
        let removed_sessions: Vec<String> = state
            .sessions
            .iter()
            .filter_map(|(id, session)| {
                (session.workspace_id.as_deref() == Some(key.as_str())).then_some(id.clone())
            })
            .collect();
        for session_id in &removed_sessions {
            state.sessions.remove(session_id);
            state.messages.remove(session_id);
            // Dropping the session drops its conversation bindings too —
            // leftover rows would keep zero-workspace artifacts alive forever
            // and block the orphan sweep (review round-5 P2: PG parity).
            let session_artifacts: Vec<String> = state
                .conversation_document_bindings
                .iter()
                .filter(|row| row.conversation_id == *session_id)
                .map(|row| row.artifact_id.clone())
                .collect();
            state
                .conversation_document_bindings
                .retain(|row| row.conversation_id != *session_id);
            for artifact_id in session_artifacts {
                mark_artifact_if_unbound(&mut state, &artifact_id);
            }
        }
        Ok(true)
    }

    async fn get_document_scope_states(
        &self,
        auth: &AuthContext,
        document_ids: &[Uuid],
    ) -> Result<Vec<DocumentScopeState>, AppError> {
        let state = self.state.read().await;
        let mut result = Vec::new();
        for id in document_ids {
            if let Some(stored) = state.documents.get(&id.to_string())
                && org_matches(auth, &stored.document.owner_user_id)
            {
                result.push(DocumentScopeState {
                    document_id: *id,
                    status: stored.document.status.clone(),
                });
            }
        }
        Ok(result)
    }

    /// Memory mode has no facet data plane — grouping input is empty.
    async fn document_facet_labels(
        &self,
        _auth: &AuthContext,
        _document_ids: &[Uuid],
    ) -> Result<Vec<DocumentFacetLabelRow>, AppError> {
        Ok(Vec::new())
    }

    async fn workspace_source_groups(
        &self,
        auth: &AuthContext,
        workspace_id: Uuid,
    ) -> Result<Option<serde_json::Value>, AppError> {
        let state = self.state.read().await;
        let key = workspace_id.to_string();
        let Some(ws) = state.workspaces.get(&key) else {
            return Ok(None);
        };
        if !org_matches(auth, &ws.owner_user_id) {
            return Ok(None);
        }
        Ok(state.workspace_source_groups.get(&key).cloned())
    }

    async fn save_workspace_source_groups(
        &self,
        auth: &AuthContext,
        workspace_id: Uuid,
        groups: Option<&serde_json::Value>,
    ) -> Result<(), AppError> {
        let mut state = self.state.write().await;
        let key = workspace_id.to_string();
        let Some(ws) = state.workspaces.get(&key) else {
            return Err(AppError::not_found("workspace_not_found", "workspace not found"));
        };
        if !org_matches(auth, &ws.owner_user_id) {
            return Err(AppError::not_found("workspace_not_found", "workspace not found"));
        }
        match groups {
            Some(value) => {
                state.workspace_source_groups.insert(key, value.clone());
            }
            None => {
                state.workspace_source_groups.remove(&key);
            }
        }
        Ok(())
    }

    async fn list_sources(
        &self,
        _auth: &AuthContext,
        _workspace_id: Option<Uuid>,
    ) -> Result<Vec<SourceRow>, AppError> {
        Ok(Vec::new())
    }

    async fn list_documents(
        &self,
        auth: &AuthContext,
        workspace_id: Option<Uuid>,
        document_id: Option<Uuid>,
    ) -> Result<Vec<Document>, AppError> {
        let state = self.state.read().await;
        let notebook_filter = workspace_id.map(|id| id.to_string());
        let document_filter = document_id.map(|id| id.to_string());
        Ok(state
            .documents
            .values()
            .filter(|stored| org_matches(auth, &stored.document.owner_user_id))
            .filter(|stored| {
                notebook_filter
                    .as_ref()
                    .map(|id| {
                        state.workspace_document_bindings.iter().any(|row| {
                            row.artifact_id == stored.document.id && row.workspace_id == *id
                        })
                    })
                    .unwrap_or(true)
            })
            .filter(|stored| {
                document_filter
                    .as_ref()
                    .map(|id| stored.document.id == *id)
                    .unwrap_or(true)
            })
            .filter(|stored| !is_deleting_or_deleted(&stored.document.status))
            .map(|stored| stored.document.clone())
            .collect())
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
        let now = now_rfc3339();
        let document = Document {
            id: new_id(),
            owner_user_id: current_owner_user_id(auth),
            workspace_id: Some(workspace_id.to_string()),
            owner_id: current_user_id(auth),
            file_name: filename.to_string(),
            mime_type: mime_type.to_string(),
            file_size,
            origin: origin.to_string(),
            status: DocumentStatus::Pending,
            pipeline_stage: None,
            pipeline_done: None,
            pipeline_total: None,
            chunk_count: 0,
            created_at: now.clone(),
            updated_at: now,
        };
        let stored = crate::StoredDocument {
            document: document.clone(),
            content: String::new(),
            summary: None,
            parsed_items: Vec::new(),
        };
        let mut state = self.state.write().await;
        state.documents.insert(document.id.clone(), stored);
        state.workspace_document_bindings.push(WorkspaceBindingRow {
            binding_id: new_id(),
            artifact_id: document.id.clone(),
            workspace_id: workspace_id.to_string(),
            parse_version: None,
        });
        Ok(document)
    }

    async fn upsert_published_document(
        &self,
        auth: &AuthContext,
        input: crate::PublishedDocumentUpsert,
    ) -> Result<Document, AppError> {
        let now = now_rfc3339();
        let id = input.document_id.to_string();
        let mut state = self.state.write().await;
        let document = if let Some(existing) = state.documents.get_mut(&id) {
            existing.document.owner_user_id = current_owner_user_id(auth);
            existing.document.workspace_id = Some(input.workspace_id.to_string());
            existing.document.file_name = input.filename.clone();
            existing.document.mime_type = input.mime_type.clone();
            existing.document.status = DocumentStatus::Completed;
            existing.document.chunk_count = input.chunk_count;
            existing.document.updated_at = now;
            if input.summary.is_some() {
                existing.summary = input.summary.clone();
            }
            existing.document.clone()
        } else {
            let document = Document {
                id: id.clone(),
                owner_user_id: current_owner_user_id(auth),
                workspace_id: Some(input.workspace_id.to_string()),
                owner_id: current_user_id(auth),
                file_name: input.filename.clone(),
                mime_type: input.mime_type.clone(),
                file_size: 0,
                origin: "upload".to_string(),
                status: DocumentStatus::Completed,
                pipeline_stage: None,
                pipeline_done: None,
                pipeline_total: None,
                chunk_count: input.chunk_count,
                created_at: now.clone(),
                updated_at: now,
            };
            state.documents.insert(
                id,
                crate::StoredDocument {
                    document: document.clone(),
                    content: String::new(),
                    summary: input.summary,
                    parsed_items: Vec::new(),
                },
            );
            document
        };
        Ok(document)
    }

    async fn create_session_document(
        &self,
        auth: &AuthContext,
        conversation_id: Uuid,
        filename: &str,
        file_size: u64,
        mime_type: &str,
    ) -> Result<Document, AppError> {
        let now = now_rfc3339();
        let document = Document {
            id: new_id(),
            owner_user_id: current_owner_user_id(auth),
            workspace_id: None,
            owner_id: current_user_id(auth),
            file_name: filename.to_string(),
            mime_type: mime_type.to_string(),
            file_size,
            origin: "upload".to_string(),
            status: DocumentStatus::Pending,
            pipeline_stage: None,
            pipeline_done: None,
            pipeline_total: None,
            chunk_count: 0,
            created_at: now.clone(),
            updated_at: now,
        };
        let mut state = self.state.write().await;
        if !state.sessions.contains_key(&conversation_id.to_string()) {
            return Err(AppError::not_found(
                "session_not_found",
                "session not found",
            ));
        }
        state.documents.insert(
            document.id.clone(),
            crate::StoredDocument {
                document: document.clone(),
                content: String::new(),
                summary: None,
                parsed_items: Vec::new(),
            },
        );
        state
            .conversation_document_bindings
            .push(ConversationBindingRow {
                binding_id: new_id(),
                artifact_id: document.id.clone(),
                conversation_id: conversation_id.to_string(),
                parse_version: None,
            });
        Ok(document)
    }

    async fn completed_workspace_binding_versions(
        &self,
        auth: &AuthContext,
        workspace_id: Uuid,
    ) -> Result<Vec<WorkspaceBindingVersion>, AppError> {
        let state = self.state.read().await;
        let mut versions = Vec::new();
        for row in &state.workspace_document_bindings {
            if row.workspace_id != workspace_id.to_string() {
                continue;
            }
            let Some(stored) = state.documents.get(&row.artifact_id) else {
                continue;
            };
            if !org_matches(auth, &stored.document.owner_user_id)
                || !matches!(stored.document.status, DocumentStatus::Completed)
            {
                continue;
            }
            versions.push(WorkspaceBindingVersion {
                binding_id: row.binding_id.clone(),
                artifact_id: row.artifact_id.clone(),
                parse_version: row.parse_version.clone(),
            });
        }
        Ok(versions)
    }

    async fn list_session_files(
        &self,
        auth: &AuthContext,
        conversation_id: Uuid,
    ) -> Result<Vec<contracts::documents::SessionFileRow>, AppError> {
        let state = self.state.read().await;
        let mut files = Vec::new();
        let rows: Vec<&ConversationBindingRow> = state
            .conversation_document_bindings
            .iter()
            .filter(|row| row.conversation_id == conversation_id.to_string())
            .collect();
        for row in rows {
            let Some(stored) = state.documents.get(&row.artifact_id) else {
                continue;
            };
            if !org_matches(auth, &stored.document.owner_user_id) {
                continue;
            }
            if is_deleting_or_deleted(&stored.document.status) {
                continue;
            }
            files.push(contracts::documents::SessionFileRow {
                binding_id: row.binding_id.clone(),
                document_id: stored.document.id.clone(),
                file_name: stored.document.file_name.clone(),
                mime_type: stored.document.mime_type.clone(),
                file_size: stored.document.file_size,
                status: stored.document.status.as_str().to_string(),
                parse_version: row.parse_version.clone(),
                created_at: stored.document.created_at.clone(),
            });
        }
        Ok(files)
    }

    async fn delete_session_file_binding(
        &self,
        auth: &AuthContext,
        conversation_id: Uuid,
        binding_id: Uuid,
    ) -> Result<Option<String>, AppError> {
        let mut state = self.state.write().await;
        // Enforce ownership of the conversation before removing the binding.
        if !state
            .sessions
            .get(&conversation_id.to_string())
            .map(|session| org_matches(auth, &session.owner_user_id))
            .unwrap_or(false)
        {
            return Ok(None);
        }
        let position = state.conversation_document_bindings.iter().position(|row| {
            row.binding_id == binding_id.to_string()
                && row.conversation_id == conversation_id.to_string()
        });
        let Some(position) = position else {
            return Ok(None);
        };
        let removed = state.conversation_document_bindings.remove(position);
        Ok(Some(removed.artifact_id))
    }

    async fn get_document_task_seed(
        &self,
        auth: &AuthContext,
        document_id: Uuid,
    ) -> Result<Option<DocumentTaskSeed>, AppError> {
        let state = self.state.read().await;
        let Some(stored) = state.documents.get(&document_id.to_string()) else {
            return Ok(None);
        };
        if !org_matches(auth, &stored.document.owner_user_id) {
            return Ok(None);
        }
        let doc = &stored.document;
        let binding = state
            .workspace_document_bindings
            .iter()
            .find(|row| row.artifact_id == doc.id);
        let workspace_id = binding.map(|row| row.workspace_id.clone());
        Ok(Some(DocumentTaskSeed {
            document_id: doc.id.clone(),
            owner_user_id: doc.owner_user_id.clone(),
            workspace_id: workspace_id.clone(),
            filename: doc.file_name.clone(),
            mime_type: doc.mime_type.clone(),
            file_size: doc.file_size,
            object_path: match workspace_id {
                Some(workspace_id) => format!("{}/{}/{}", doc.owner_user_id, workspace_id, doc.id),
                None => format!("{}/_sessions/{}", doc.owner_user_id, doc.id),
            },
            status: doc.status.clone(),
        }))
    }

    async fn set_document_status(
        &self,
        auth: &AuthContext,
        document_id: Uuid,
        status: DocumentStatus,
    ) -> Result<bool, AppError> {
        let mut state = self.state.write().await;
        let Some(stored) = state.documents.get_mut(&document_id.to_string()) else {
            return Ok(false);
        };
        if !org_matches(auth, &stored.document.owner_user_id) {
            return Ok(false);
        }
        if is_deleting_or_deleted(&stored.document.status) {
            return Ok(false);
        }
        stored.document.status = status;
        stored.document.updated_at = now_rfc3339();
        Ok(true)
    }

    async fn set_document_upload_invalid(
        &self,
        auth: &AuthContext,
        document_id: Uuid,
        _detail: &str,
    ) -> Result<DocumentUploadMutationOutcome, AppError> {
        let mut state = self.state.write().await;
        let Some(stored) = state.documents.get_mut(&document_id.to_string()) else {
            return Ok(DocumentUploadMutationOutcome::NotFound);
        };
        if !org_matches(auth, &stored.document.owner_user_id) {
            return Ok(DocumentUploadMutationOutcome::NotFound);
        }
        if !upload_status_mutable(&stored.document.status) {
            return Ok(DocumentUploadMutationOutcome::StatusConflict(
                stored.document.status.clone(),
            ));
        }
        stored.document.status = DocumentStatus::UploadInvalid;
        stored.document.updated_at = now_rfc3339();
        Ok(DocumentUploadMutationOutcome::Updated)
    }

    async fn queue_validated_document_upload(
        &self,
        auth: &AuthContext,
        document_id: Uuid,
        size_bytes: u64,
        _sha256_hex: Option<&str>,
        task: &IngestionTask,
    ) -> Result<DocumentUploadQueueOutcome, AppError> {
        let mut state = self.state.write().await;
        let Some(stored) = state.documents.get_mut(&document_id.to_string()) else {
            return Ok(DocumentUploadQueueOutcome::NotFound);
        };
        if !org_matches(auth, &stored.document.owner_user_id) {
            return Ok(DocumentUploadQueueOutcome::NotFound);
        }
        if !upload_status_mutable(&stored.document.status) {
            return Ok(DocumentUploadQueueOutcome::StatusConflict(
                stored.document.status.clone(),
            ));
        }
        stored.document.status = DocumentStatus::Queued;
        stored.document.file_size = size_bytes;
        stored.document.updated_at = now_rfc3339();
        let task_inserted = state
            .ingestion_task_keys
            .insert(task.idempotency_key.clone());
        Ok(DocumentUploadQueueOutcome::Queued { task_inserted })
    }

    async fn delete_document_if_unbound(
        &self,
        auth: &AuthContext,
        document_id: Uuid,
    ) -> Result<bool, AppError> {
        let mut state = self.state.write().await;
        let key = document_id.to_string();
        let Some(stored) = state.documents.get(&key) else {
            return Ok(false);
        };
        if !org_matches(auth, &stored.document.owner_user_id) {
            return Ok(false);
        }
        if is_deleting_or_deleted(&stored.document.status) {
            return Ok(false);
        }
        // Owner and terminal-state checks are this port's eligibility boundary;
        // the shared helper owns both the zero-binding judgment and transition.
        Ok(crate::state_types::mark_artifact_if_unbound(
            &mut state, &key,
        ))
    }

    async fn update_document(
        &self,
        auth: &AuthContext,
        document_id: Uuid,
        filename: Option<&str>,
        status: Option<DocumentStatus>,
    ) -> Result<bool, AppError> {
        let mut state = self.state.write().await;
        let Some(stored) = state.documents.get_mut(&document_id.to_string()) else {
            return Ok(false);
        };
        if !org_matches(auth, &stored.document.owner_user_id) {
            return Ok(false);
        }
        if is_deleting_or_deleted(&stored.document.status) {
            return Ok(false);
        }
        if let Some(filename) = filename {
            stored.document.file_name = filename.to_string();
        }
        if let Some(status) = status {
            stored.document.status = status;
        }
        stored.document.updated_at = now_rfc3339();
        Ok(true)
    }

    async fn delete_document(
        &self,
        auth: &AuthContext,
        document_id: Uuid,
    ) -> Result<DocumentDeletionOutcome, AppError> {
        let mut state = self.state.write().await;
        let key = document_id.to_string();
        let Some(stored) = state.documents.get_mut(&key) else {
            return Ok(DocumentDeletionOutcome::NotFound);
        };
        if !org_matches(auth, &stored.document.owner_user_id) {
            return Ok(DocumentDeletionOutcome::NotFound);
        }
        match stored.document.status {
            DocumentStatus::Deleted => return Ok(DocumentDeletionOutcome::AlreadyDeleted),
            DocumentStatus::Deleting => {
                return Ok(DocumentDeletionOutcome::AlreadyDeleting {
                    task_inserted: false,
                });
            }
            _ => {}
        }
        stored.document.status = DocumentStatus::Deleting;
        stored.document.updated_at = now_rfc3339();
        Ok(DocumentDeletionOutcome::Queued {
            task_inserted: false,
        })
    }

    async fn get_document_content(
        &self,
        auth: &AuthContext,
        document_id: Uuid,
    ) -> Result<Option<DocumentContentResponse>, AppError> {
        let state = self.state.read().await;
        let Some(stored) = state.documents.get(&document_id.to_string()) else {
            return Ok(None);
        };
        if !org_matches(auth, &stored.document.owner_user_id) {
            return Ok(None);
        }
        if is_deleting_or_deleted(&stored.document.status) {
            return Ok(None);
        }
        Ok(Some(DocumentContentResponse {
            content: stored.content.clone(),
            summary: stored.summary.clone(),
        }))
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
        let state = self.state.read().await;
        let Some(stored) = state.documents.get(&document_id.to_string()) else {
            return Err(AppError::not_found(
                "document_not_found",
                "document not found",
            ));
        };
        if !org_matches(auth, &stored.document.owner_user_id) {
            return Err(AppError::not_found(
                "document_not_found",
                "document not found",
            ));
        }
        if is_deleting_or_deleted(&stored.document.status) {
            return Err(AppError::not_found(
                "document_not_found",
                "document not found",
            ));
        }
        let items = stored
            .parsed_items
            .iter()
            .skip(cursor_offset)
            .take(limit)
            .cloned()
            .collect::<Vec<_>>();
        let next_cursor = cursor_offset + items.len();
        Ok(ParsedPreviewResponse {
            items,
            has_more: next_cursor < stored.parsed_items.len(),
            next_cursor,
            summary: stored.summary.clone(),
        })
    }

    async fn list_local_source_bindings(
        &self,
        auth: &AuthContext,
        workspace_id: Uuid,
    ) -> Result<Vec<crate::domain_rows::LocalSourceBinding>, AppError> {
        let state = self.state.read().await;
        let workspace_id = workspace_id.to_string();
        Ok(state
            .local_sources
            .values()
            .filter(|binding| org_matches(auth, &binding.owner_user_id))
            .filter(|binding| {
                state.workspace_document_bindings.iter().any(|row| {
                    row.artifact_id == binding.document_id && row.workspace_id == workspace_id
                })
            })
            .filter(|binding| {
                state
                    .documents
                    .get(&binding.document_id)
                    .map(|stored| !is_deleting_or_deleted(&stored.document.status))
                    .unwrap_or(false)
            })
            .cloned()
            .collect())
    }

    async fn upsert_local_source_binding(
        &self,
        auth: &AuthContext,
        binding: &crate::domain_rows::LocalSourceBinding,
    ) -> Result<(), AppError> {
        let mut binding = binding.clone();
        if binding.owner_user_id.is_empty() {
            binding.owner_user_id = current_owner_user_id(auth);
        }
        let mut state = self.state.write().await;
        // Self-heal residue first: bindings on tombstoned documents must not
        // hold the UNIQUE(owner, path) slot — mirror the PG delete.
        let stale_keys: Vec<String> = state
            .local_sources
            .iter()
            .filter(|(doc_id, existing)| {
                doc_id.as_str() != binding.document_id
                    && existing.path == binding.path
                    && state
                        .documents
                        .get(*doc_id)
                        .map(|stored| is_deleting_or_deleted(&stored.document.status))
                        .unwrap_or(false)
            })
            .map(|(doc_id, _)| doc_id.clone())
            .collect();
        for doc_id in stale_keys {
            state.local_sources.remove(&doc_id);
        }
        // Mirror UNIQUE(owner_user_id, path): a path already bound to a
        // different live document is a conflict, not an overwrite.
        if state.local_sources.values().any(|existing| {
            existing.owner_user_id == binding.owner_user_id
                && existing.path == binding.path
                && existing.document_id != binding.document_id
        }) {
            return Err(AppError::conflict(
                "local_source_path_bound",
                "path already bound to another document",
            ));
        }
        state
            .local_sources
            .insert(binding.document_id.clone(), binding);
        Ok(())
    }

    async fn find_local_source_binding_by_path(
        &self,
        auth: &AuthContext,
        path: &str,
    ) -> Result<Option<crate::domain_rows::LocalSourceBinding>, AppError> {
        let state = self.state.read().await;
        Ok(state
            .local_sources
            .values()
            .find(|binding| {
                org_matches(auth, &binding.owner_user_id)
                    && binding.path == path
                    // Dead-doc residue doesn't count — the path stays re-bindable.
                    && state
                        .documents
                        .get(&binding.document_id)
                        .map(|stored| !is_deleting_or_deleted(&stored.document.status))
                        .unwrap_or(false)
            })
            .cloned())
    }

    async fn list_local_dir_bindings(
        &self,
        auth: &AuthContext,
        workspace_id: Uuid,
    ) -> Result<Vec<crate::domain_rows::LocalDirBinding>, AppError> {
        let state = self.state.read().await;
        let workspace_id = workspace_id.to_string();
        Ok(state
            .local_dirs
            .values()
            .filter(|binding| {
                org_matches(auth, &binding.owner_user_id) && binding.workspace_id == workspace_id
            })
            .cloned()
            .collect())
    }

    async fn upsert_local_dir_binding(
        &self,
        auth: &AuthContext,
        binding: &crate::domain_rows::LocalDirBinding,
    ) -> Result<(), AppError> {
        let mut binding = binding.clone();
        if binding.owner_user_id.is_empty() {
            binding.owner_user_id = current_owner_user_id(auth);
        }
        let key = format!("{}:{}", binding.workspace_id, binding.path);
        let mut state = self.state.write().await;
        state.local_dirs.insert(key, binding);
        Ok(())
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
        let mut state = self.state.write().await;
        let key = document_id.to_string();
        let Some(binding) = state.local_sources.get_mut(&key) else {
            return Ok(false);
        };
        if !org_matches(auth, &binding.owner_user_id) {
            return Ok(false);
        }
        binding.mtime_ns = mtime_ns;
        binding.size_bytes = size_bytes;
        binding.sha256_hex = sha256_hex.map(|value| value.to_string());
        binding.last_scan_ns = scanned_at_ns;
        Ok(true)
    }

    async fn delete_local_source_binding(
        &self,
        _auth: &AuthContext,
        document_id: Uuid,
    ) -> Result<(), AppError> {
        let mut state = self.state.write().await;
        state.local_sources.remove(&document_id.to_string());
        Ok(())
    }

    async fn enqueue_ingestion_task(&self, task: &IngestionTask) -> Result<bool, AppError> {
        let mut state = self.state.write().await;
        Ok(state.ingestion_task_keys.insert(task.idempotency_key.clone()))
    }

    async fn append_audit_record(&self, _record: &AuditRecord) -> Result<(), AppError> {
        Ok(())
    }
}

#[derive(Default, Clone)]
pub struct MemoryBillingQuotaPort;

#[async_trait]
impl BillingQuotaPort for MemoryBillingQuotaPort {
    async fn ensure_storage_bytes_quota(
        &self,
        _auth: &AuthContext,
        _bytes: i64,
    ) -> Result<(), AppError> {
        Ok(())
    }

    async fn notebook_exists(
        &self,
        _auth: &AuthContext,
        _workspace_id: Uuid,
    ) -> Result<bool, AppError> {
        Ok(true)
    }
}
