//! ADR-0015: local-path source binding + query-entry reconcile.
//!
//! Bound documents keep a filesystem fingerprint (mtime/size/sha256). Every
//! workspace query runs a stat pass first; drift refreshes the stored object
//! and queues a document-level recompile via the existing reindex path, while
//! missing files tombstone through the existing deletion cascade. The verdict
//! is always the fingerprint — triggers only decide when to look.

use app_billing::BillingContext;
use app_core::{
    AnalyticsServiceCtx, LocalSourceBinding, LocalSourceScanReport, StorageContext,
    current_owner_user_id, current_user_id, parse_uuid_or_app_error,
};
use common::AppError;
use contracts::auth_runtime::AuthContext;
use contracts::documents::{AddLocalSourceResponse, DocumentStatus};
use ingestion::{AuditAction, IngestDocumentPayload, ReindexReason, build_ingest_task, task_audit};
use sha2::{Digest, Sha256};
use std::io::ErrorKind;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};
use tracing::{info, warn};
use uuid::Uuid;

use crate::analytics_helpers::record_product_event_if_available;
use crate::document_context::DocumentContext;
use crate::documents::ensure_document_upload_allowed;
use crate::helpers::{document_is_deleting_or_deleted, handle_upload_queue_outcome};

fn unix_nanos(time: SystemTime) -> i64 {
    time.duration_since(UNIX_EPOCH)
        .map(|duration| i64::try_from(duration.as_nanos()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

fn now_nanos() -> i64 {
    unix_nanos(SystemTime::now())
}

/// Read the file once and return (sha256 hex, bytes) — the same bytes feed the
/// object-store refresh on a dirty verdict, so nothing is read twice.
async fn fingerprint_file(path: &str) -> Result<(String, Vec<u8>), AppError> {
    let bytes = tokio::fs::read(path).await.map_err(|error| {
        AppError::internal(format!("local source read failed for {path}: {error}"))
    })?;
    Ok((format!("{:x}", Sha256::digest(&bytes)), bytes))
}

/// Document-oriented extension → MIME guess for path-bound sources.
/// `common::infer_mime_type` only covers images; uploads carry an explicit
/// client-supplied mime so no shared helper exists.
fn guess_local_mime(path: &Path) -> &'static str {
    let ext = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    match ext.as_str() {
        "txt" | "log" => "text/plain",
        "md" | "markdown" => "text/markdown",
        "csv" => "text/csv",
        "html" | "htm" => "text/html",
        "json" => "application/json",
        "pdf" => "application/pdf",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "doc" => "application/msword",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "xls" => "application/vnd.ms-excel",
        "pptx" => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        "ppt" => "application/vnd.ms-powerpoint",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        _ => "application/octet-stream",
    }
}

/// stat coarse filter: `(mtime, size)` equal and older than the last scan means
/// clean with zero reads. `file_mtime >= last_scan` is the git racily-clean
/// case — a same-tick write could hide behind an unchanged fingerprint tuple,
/// so it earns one sha recheck.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ScanClass {
    Clean,
    Suspect,
}

fn classify_scan(binding: &LocalSourceBinding, mtime_ns: i64, size_bytes: i64) -> ScanClass {
    let stat_clean = mtime_ns == binding.mtime_ns && size_bytes == binding.size_bytes;
    let racy_window = mtime_ns >= binding.last_scan_ns;
    if stat_clean && !racy_window {
        ScanClass::Clean
    } else {
        ScanClass::Suspect
    }
}

/// What the filesystem currently shows for a bound path — the fingerprint
/// tuple the verdict was made against. Persisted verbatim on refingerprint /
/// post-enqueue so stored truth always matches what the scan observed.
struct ObservedFingerprint {
    mtime_ns: i64,
    size_bytes: i64,
    sha256_hex: String,
    scanned_at_ns: i64,
}

impl DocumentContext {
    /// ADR-0015 §2: bind a local file to a workspace document. Server-side
    /// ingest — the file is read, snapshotted into the object store, queued
    /// for the standard pipeline, and bound for freshness reconcile.
    pub async fn add_local_source(
        &self,
        auth: &AuthContext,
        storage: &StorageContext,
        billing: &BillingContext,
        analytics: &AnalyticsServiceCtx,
        workspace_id: &str,
        path: &str,
    ) -> Result<AddLocalSourceResponse, AppError> {
        self.ensure_local_sources_enabled()?;
        let path = path.trim();
        if path.is_empty() {
            return Err(AppError::validation("path_required", "path is required"));
        }
        let canonical = tokio::fs::canonicalize(path).await.map_err(|error| {
            AppError::validation(
                "local_source_unreadable",
                format!("local source path is not readable: {error}"),
            )
        })?;
        let metadata = tokio::fs::metadata(&canonical).await.map_err(|error| {
            AppError::validation(
                "local_source_unreadable",
                format!("local source path is not readable: {error}"),
            )
        })?;
        if !metadata.is_file() {
            return Err(AppError::validation(
                "local_source_not_file",
                "local source path must point to a regular file",
            ));
        }
        let canonical_path = canonical.to_string_lossy().to_string();
        let filename = canonical
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or("local-source")
            .to_string();
        let mime_type = guess_local_mime(&canonical);
        let file_size = metadata.len();

        let store = crate::document_context::require_document_store(storage)?;
        let workspace_uuid =
            parse_uuid_or_app_error(workspace_id, "workspace_not_found", "workspace not found")?;
        if store.get_workspace(auth, workspace_uuid).await?.is_none() {
            return Err(AppError::not_found(
                "workspace_not_found",
                "workspace not found",
            ));
        }
        ensure_document_upload_allowed(
            auth,
            storage,
            billing,
            filename.trim(),
            mime_type,
            file_size,
        )
        .await?;

        let (sha256_hex, bytes) = fingerprint_file(&canonical_path).await?;
        let document = store
            .create_document(
                auth,
                workspace_uuid,
                filename.trim(),
                file_size,
                mime_type,
                "upload",
            )
            .await?;
        let _ = store
            .claim_workspace_title(auth, workspace_uuid, filename.trim())
            .await;
        let document_uuid =
            parse_uuid_or_app_error(&document.id, "document_not_found", "document not found")?;
        // Every failure after create_document leaves an untracked orphan — a
        // queued or pending doc with no binding that a retry would duplicate.
        // Tombstone it on the way out.
        if let Err(error) = self
            .stage_local_document(
                auth,
                storage,
                &store,
                &document.id,
                document_uuid,
                &canonical_path,
                &bytes,
                &sha256_hex,
                file_size,
                metadata.modified().map(unix_nanos).unwrap_or_default(),
            )
            .await
        {
            if let Err(cleanup_error) = store.delete_document(auth, document_uuid).await {
                warn!(
                    document_id = %document.id,
                    error = %cleanup_error,
                    "local source orphan tombstone failed — untracked doc remains"
                );
            }
            return Err(error);
        }
        record_product_event_if_available(
            auth,
            analytics,
            analytics::ProductEventName::DocumentUploadStarted,
            analytics::Surface::Workspace,
            analytics::ResultTag::Success,
            None,
            Some(workspace_uuid),
            serde_json::json!({
                "document_id": document.id.clone(),
                "filename": filename.trim(),
                "file_size": file_size,
                "source": "local_path",
            }),
        )
        .await;
        info!(
            document_id = %document.id,
            path = %canonical_path,
            "local source bound for freshness reconcile"
        );
        Ok(AddLocalSourceResponse {
            document_id: document.id.clone(),
            path: canonical_path,
            status: "queued".to_string(),
        })
    }

    /// Post-create stages of `add_local_source`: snapshot bytes → ingest queue
    /// → audit → binding row. Any failure is compensated by the caller.
    async fn stage_local_document(
        &self,
        auth: &AuthContext,
        storage: &StorageContext,
        store: &std::sync::Arc<dyn app_core::DocumentStorePort>,
        document_id: &str,
        document_uuid: Uuid,
        canonical_path: &str,
        bytes: &[u8],
        sha256_hex: &str,
        file_size: u64,
        file_mtime_ns: i64,
    ) -> Result<(), AppError> {
        let seed = store
            .get_document_task_seed(auth, document_uuid)
            .await?
            .ok_or_else(|| AppError::not_found("document_not_found", "document not found"))?;
        storage
            .object_store()
            .put(&seed.object_path, bytes)
            .await
            .map_err(|error| AppError::internal(error.to_string()))?;

        let task = build_ingest_task(
            seed.owner_user_id.clone(),
            seed.workspace_id.clone(),
            seed.document_id.clone(),
            Some(current_user_id(auth)),
            IngestDocumentPayload {
                source_uri: format!("local://{}", canonical_path),
                object_path: seed.object_path.clone(),
                mime_type: seed.mime_type.clone(),
                filename: seed.filename.clone(),
                file_size,
            },
        );
        let queue_outcome = store
            .queue_validated_document_upload(
                auth,
                document_uuid,
                file_size,
                Some(sha256_hex),
                &task,
            )
            .await?;
        handle_upload_queue_outcome(queue_outcome)?;
        store
            .append_audit_record(&task_audit(
                &task,
                AuditAction::TaskEnqueued,
                serde_json::json!({
                    "kind": task.kind,
                    "document_id": task.document_id,
                    "object_path": seed.object_path,
                    "local_path": canonical_path,
                }),
            ))
            .await?;
        store
            .upsert_local_source_binding(
                auth,
                &LocalSourceBinding {
                    document_id: document_id.to_string(),
                    owner_user_id: current_owner_user_id(auth),
                    path: canonical_path.to_string(),
                    mtime_ns: file_mtime_ns,
                    size_bytes: i64::try_from(file_size).unwrap_or(i64::MAX),
                    sha256_hex: Some(sha256_hex.to_string()),
                    last_scan_ns: now_nanos(),
                },
            )
            .await
    }

    /// ADR-0015 §4: query-entry reconcile. Stats every bound path, evicts and
    /// recompiles drifted documents, tombstones missing ones. Best-effort by
    /// design: store/filesystem failures degrade to skips, never break queries.
    pub async fn reconcile_local_sources(
        &self,
        auth: &AuthContext,
        storage: &StorageContext,
        workspace_id: &str,
    ) -> LocalSourceScanReport {
        let mut report = LocalSourceScanReport::default();
        if !self.local_sources_enabled() {
            return report;
        }
        let Some(store) = storage.document_store() else {
            return report;
        };
        let Ok(workspace_uuid) = Uuid::parse_str(workspace_id) else {
            return report;
        };
        let bindings = match store
            .list_local_source_bindings(auth, workspace_uuid)
            .await
        {
            Ok(bindings) => bindings,
            Err(error) => {
                warn!(workspace_id = %workspace_id, error = %error, "local source reconcile skipped");
                return report;
            }
        };
        report.bound = bindings.len();
        // Whole-scan wall budget alongside the per-binding cap: a workspace
        // with many suspect files must not hold the calling query hostage.
        let scan_started = std::time::Instant::now();
        let scan_budget = std::time::Duration::from_secs(30);
        for (index, binding) in bindings.into_iter().enumerate() {
            if scan_started.elapsed() > scan_budget {
                warn!(
                    workspace_id = %workspace_id,
                    deferred = report.bound - index,
                    "local source reconcile budget exhausted; remainder deferred to next scan"
                );
                report.failed += report.bound - index;
                break;
            }
            // Cap per-binding work: a stalled filesystem or fifo-swap on the
            // path must not hang the calling query.
            if tokio::time::timeout(
                std::time::Duration::from_secs(10),
                self.reconcile_one(auth, storage, &store, &binding, &mut report),
            )
            .await
            .is_err()
            {
                warn!(
                    document_id = %binding.document_id,
                    path = %binding.path,
                    "local source reconcile timed out"
                );
                report.failed += 1;
            }
        }
        if report.recompiled > 0 || report.deleted > 0 || report.failed > 0 {
            info!(
                workspace_id = %workspace_id,
                bound = report.bound,
                recompiled = report.recompiled,
                deleted = report.deleted,
                failed = report.failed,
                "local source reconcile"
            );
        }
        report
    }

    async fn reconcile_one(
        &self,
        auth: &AuthContext,
        storage: &StorageContext,
        store: &std::sync::Arc<dyn app_core::DocumentStorePort>,
        binding: &LocalSourceBinding,
        report: &mut LocalSourceScanReport,
    ) {
        let Ok(document_uuid) = Uuid::parse_str(&binding.document_id) else {
            warn!(document_id = %binding.document_id, "local source binding has invalid document id");
            report.failed += 1;
            return;
        };
        let metadata = match tokio::fs::metadata(&binding.path).await {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                self.tombstone_source(auth, store, binding, document_uuid, report)
                    .await;
                return;
            }
            Err(error) => {
                warn!(
                    document_id = %binding.document_id,
                    path = %binding.path,
                    error = %error,
                    "local source stat failed; will retry next scan"
                );
                report.failed += 1;
                return;
            }
        };
        // The path stopped being a readable regular file (swapped for a dir,
        // grown past the ingest cap, etc.) — the document can never be fresh
        // again, so it leaves the workspace like a deleted file.
        let oversized = metadata.len() > storage.max_upload_file_size_bytes();
        if !metadata.is_file() || oversized {
            self.tombstone_source(auth, store, binding, document_uuid, report)
                .await;
            return;
        }
        let mtime_ns = metadata.modified().map(unix_nanos).unwrap_or_default();
        let size_bytes = i64::try_from(metadata.len()).unwrap_or(i64::MAX);
        if classify_scan(binding, mtime_ns, size_bytes) == ScanClass::Clean {
            report.clean += 1;
            return;
        }

        // Suspect or racy: sha256 decides whether content actually drifted.
        let (sha256_hex, bytes) = match fingerprint_file(&binding.path).await {
            Ok(result) => result,
            Err(error) => {
                warn!(
                    document_id = %binding.document_id,
                    path = %binding.path,
                    error = %error,
                    "local source read failed; will retry next scan"
                );
                report.failed += 1;
                return;
            }
        };
        // stat→read TOCTOU: the file may have grown past the ingest cap while
        // being read — unusable source, same resolution as oversized stat.
        if bytes.len() as u64 > storage.max_upload_file_size_bytes() {
            self.tombstone_source(auth, store, binding, document_uuid, report)
                .await;
            return;
        }
        let scanned_at_ns = now_nanos();
        let observed = ObservedFingerprint {
            mtime_ns,
            size_bytes,
            sha256_hex,
            scanned_at_ns,
        };
        if binding.sha256_hex.as_deref() == Some(observed.sha256_hex.as_str()) {
            // Editor touch / racy-clean confirmed: content identical, refresh
            // the observed tuple and stamp the scan — no recompile.
            persist_fingerprint(store.as_ref(), auth, document_uuid, &observed).await;
            report.refingerprinted += 1;
            return;
        }
        match self
            .recompile_dirty(auth, storage, store, document_uuid, bytes, &observed)
            .await
        {
            Ok(true) => report.recompiled += 1,
            Ok(false) => {}
            Err(error) => {
                warn!(
                    document_id = %binding.document_id,
                    path = %binding.path,
                    error = %error,
                    "local source recompile failed"
                );
                report.failed += 1;
            }
        }
    }

    /// Tombstone a bound source through the existing deletion cascade
    /// (index/facet cleanup is async but real), then drop the binding row.
    /// The binding survives a failed cascade so the next scan retries — a
    /// dropped binding would leave a live doc that never reconciles.
    async fn tombstone_source(
        &self,
        auth: &AuthContext,
        store: &std::sync::Arc<dyn app_core::DocumentStorePort>,
        binding: &LocalSourceBinding,
        document_uuid: Uuid,
        report: &mut LocalSourceScanReport,
    ) {
        match store.delete_document(auth, document_uuid).await {
            Ok(_) => {
                if let Err(error) = store
                    .delete_local_source_binding(auth, document_uuid)
                    .await
                {
                    warn!(
                        document_id = %binding.document_id,
                        path = %binding.path,
                        error = %error,
                        "local source binding drop failed after tombstone"
                    );
                }
                report.deleted += 1;
            }
            Err(error) => {
                warn!(
                    document_id = %binding.document_id,
                    path = %binding.path,
                    error = %error,
                    "local source tombstone failed; binding kept for retry"
                );
                report.failed += 1;
            }
        }
    }

    /// Dirty path: refresh the object snapshot, evict the document from the
    /// retrieval surface (status flip precedes enqueue), then queue a
    /// document-level recompile with DriftDetected. The fingerprint is only
    /// persisted when the task was actually queued — a deduped enqueue means
    /// an in-flight task may have already read the object, so the stale
    /// fingerprint keeps the next scan honest. Returns whether work happened
    /// (race aborts report `false` so `recompiled` stays honest).
    async fn recompile_dirty(
        &self,
        auth: &AuthContext,
        storage: &StorageContext,
        store: &std::sync::Arc<dyn app_core::DocumentStorePort>,
        document_uuid: Uuid,
        bytes: Vec<u8>,
        observed: &ObservedFingerprint,
    ) -> Result<bool, AppError> {
        let seed = store
            .get_document_task_seed(auth, document_uuid)
            .await?
            .ok_or_else(|| AppError::not_found("document_not_found", "document not found"))?;
        if document_is_deleting_or_deleted(&seed.status) {
            if let Err(error) = store
                .delete_local_source_binding(auth, document_uuid)
                .await
            {
                warn!(
                    document_id = %document_uuid,
                    error = %error,
                    "local source binding drop failed on tombstoned doc"
                );
            }
            return Ok(false);
        }
        // Evict first (ADR §5: drifted content leaves the retrieval surface
        // immediately), then refresh the snapshot. A failed put leaves the doc
        // Queued with a stale fingerprint — the next reconcile retries it,
        // which beats serving ghost chunks meanwhile.
        let evicted = store
            .set_document_status(auth, document_uuid, DocumentStatus::Queued)
            .await?;
        if !evicted {
            // Raced with a delete — abort rather than enqueue a reindex that
            // lands after the tombstone sweep.
            return Ok(false);
        }
        storage
            .object_store()
            .put(&seed.object_path, &bytes)
            .await
            .map_err(|error| AppError::internal(error.to_string()))?;
        let inserted = self
            .enqueue_reindex_task(
                auth,
                storage,
                seed,
                ReindexReason::DriftDetected,
                Some((&observed.sha256_hex, observed.mtime_ns)),
            )
            .await?;
        if inserted {
            persist_fingerprint(store.as_ref(), auth, document_uuid, observed).await;
        }
        Ok(true)
    }
}

/// Write the observed fingerprint back to the binding. Best-effort by design:
/// a lost write leaves the stored tuple stale, and the next scan simply
/// re-verifies (sha diff → recompile → dedup or fresh enqueue) — logged so the
/// wasted recheck loop is diagnosable.
async fn persist_fingerprint(
    store: &dyn app_core::DocumentStorePort,
    auth: &AuthContext,
    document_uuid: Uuid,
    observed: &ObservedFingerprint,
) {
    if let Err(error) = store
        .update_local_source_fingerprint(
            auth,
            document_uuid,
            observed.mtime_ns,
            observed.size_bytes,
            Some(&observed.sha256_hex),
            observed.scanned_at_ns,
        )
        .await
    {
        warn!(
            document_id = %document_uuid,
            error = %error,
            "local source fingerprint persist failed; next scan re-verifies"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn binding(mtime_ns: i64, size_bytes: i64, last_scan_ns: i64) -> LocalSourceBinding {
        LocalSourceBinding {
            document_id: "doc".to_string(),
            owner_user_id: "owner".to_string(),
            path: "/tmp/x.md".to_string(),
            mtime_ns,
            size_bytes,
            sha256_hex: Some("aa".to_string()),
            last_scan_ns,
        }
    }

    #[test]
    fn classify_scan_truth_table() {
        // Stat tuple unchanged and older than the last scan → clean, no read.
        assert_eq!(
            classify_scan(&binding(100, 10, 200), 100, 10),
            ScanClass::Clean
        );
        // Same tuple but the file was touched at/after the scan tick — git's
        // racily-clean case → earns a sha recheck.
        assert_eq!(
            classify_scan(&binding(100, 10, 100), 100, 10),
            ScanClass::Suspect
        );
        // Drifted metadata always suspects.
        assert_eq!(
            classify_scan(&binding(100, 10, 200), 101, 10),
            ScanClass::Suspect
        );
        assert_eq!(
            classify_scan(&binding(100, 10, 200), 100, 11),
            ScanClass::Suspect
        );
    }
}
