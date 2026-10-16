use app_core::{DocumentTaskSeed, StorageContext, current_user_id};
use contracts::auth_runtime::AuthContext;
use common::AppError;
use ingestion::{
    AuditAction, IngestDocumentPayload, ReindexDocumentPayload, ReindexReason, build_ingest_task,
    build_reindex_task, task_audit,
};

use crate::document_context::DocumentContext;

impl DocumentContext {
    pub async fn enqueue_ingest_task(
        &self,
        auth: &AuthContext,
        storage: &StorageContext,
        seed: DocumentTaskSeed,
    ) -> Result<(), AppError> {
        let Some(store) = storage.document_store() else {
            return Ok(());
        };

        let task = build_ingest_task(
            seed.owner_user_id.clone(),
            seed.workspace_id.clone(),
            seed.document_id.clone(),
            Some(current_user_id(auth)),
            IngestDocumentPayload {
                source_uri: format!("object://{}", seed.object_path),
                object_path: seed.object_path.clone(),
                mime_type: seed.mime_type,
                filename: seed.filename,
                file_size: seed.file_size,
            },
        );
        let inserted = store.enqueue_ingestion_task(&task).await?;
        if inserted {
            store
                .append_audit_record(&task_audit(
                    &task,
                    AuditAction::TaskEnqueued,
                    serde_json::json!({
                        "kind": task.kind,
                        "document_id": task.document_id,
                        "object_path": match &task.payload {
                            ingestion::IngestionTaskPayload::IngestDocument(payload) => payload.object_path.clone(),
                            ingestion::IngestionTaskPayload::IngestUrl(payload) => payload.url.clone(),
                            ingestion::IngestionTaskPayload::ReindexDocument(_) => String::new(),
                        }
                    }),
                ))
                .await?;
        }
        Ok(())
    }

    /// Queue a document-level reindex; returns whether a live task now exists
    /// for this enqueue — true on insert AND on dead-letter resurrection, false
    /// only when a live row absorbed the request. `reason` distinguishes
    /// operator-triggered rebuilds from ADR-0015 drift recompiles in audit.
    ///
    /// `(content_sha, mtime_ns)` makes the drift path dedup actually dedup: a
    /// random revision would give every reconcile a unique key, so N
    /// concurrent queries after one edit would enqueue N tasks. Deriving the
    /// revision from the observed tuple means repeated detects of the same
    /// drift collapse onto one pending task; mtime participation keeps a
    /// re-save of identical bytes from colliding with the prior observation's
    /// key. Dead rows can't pin the key — the enqueue upsert resurrects them.
    /// Manual reindex keeps a random revision — an operator click should
    /// always enqueue.
    pub async fn enqueue_reindex_task(
        &self,
        auth: &AuthContext,
        storage: &StorageContext,
        seed: DocumentTaskSeed,
        reason: ReindexReason,
        content_observation: Option<(&str, i64)>,
    ) -> Result<bool, AppError> {
        let Some(store) = storage.document_store() else {
            return Ok(false);
        };

        let requested_revision = content_observation
            .map(|(sha, mtime_ns)| {
                u32::from_str_radix(&sha[..8.min(sha.len())], 16).unwrap_or_default()
                    ^ (mtime_ns as u32)
            })
            .unwrap_or_else(|| (uuid::Uuid::new_v4().as_u128() & u32::MAX as u128) as u32);
        let task = build_reindex_task(
            seed.owner_user_id,
            seed.workspace_id,
            seed.document_id,
            Some(current_user_id(auth)),
            ReindexDocumentPayload {
                reason: reason.clone(),
                requested_revision,
            },
        );
        let inserted = store.enqueue_ingestion_task(&task).await?;
        if inserted {
            store
                .append_audit_record(&task_audit(
                    &task,
                    AuditAction::TaskEnqueued,
                    serde_json::json!({
                        "kind": task.kind,
                        "document_id": task.document_id,
                        "reason": serde_json::to_value(&reason).unwrap_or_default(),
                    }),
                ))
                .await?;
        }
        Ok(inserted)
    }
}
