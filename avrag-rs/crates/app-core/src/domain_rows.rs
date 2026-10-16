//! Domain row types shared across ports (mapped from storage adapters).

use contracts::documents::DocumentStatus;
use uuid::Uuid;

pub use avrag_rag_core_ports::{
    ConversationHistoryHit, ConversationHistoryScope, DocumentAssetRow, MultimodalChunkRow,
    NotificationCreateParams, UserProfileRow,
};
pub use common::IndexedChunk;

#[derive(Debug, Clone)]
pub struct DocumentTaskSeed {
    pub document_id: String,
    pub owner_user_id: String,
    /// Workspace binding of the artifact when one exists (lineage); session
    /// artifacts are `None`. Scope truth is the typed binding tables.
    pub workspace_id: Option<String>,
    pub filename: String,
    pub mime_type: String,
    pub file_size: u64,
    pub object_path: String,
    pub status: DocumentStatus,
}

/// ADR-0015 §2/§6: local-path binding for file-level freshness. The fingerprint
/// tuple is the authoritative drift verdict — `mtime_ns`/`size_bytes` coarse
/// filter, `sha256_hex` confirm; `last_scan_ns` (unix nanos) drives the
/// racy-clean recheck rule (`file_mtime >= last_scan` forces one sha pass).
#[derive(Debug, Clone)]
pub struct LocalSourceBinding {
    pub document_id: String,
    pub owner_user_id: String,
    pub path: String,
    /// Set when this binding was created by a directory mount — distinguishes
    /// dir-managed files (eligible for readdir add/remove diffing) from
    /// manually-bound single files.
    pub dir_path: Option<String>,
    pub mtime_ns: i64,
    pub size_bytes: i64,
    pub sha256_hex: Option<String>,
    pub last_scan_ns: i64,
}

/// ADR-0015 §9: directory→workspace mount. Files under `path` (canonical
/// directory) enter the workspace as ordinary bound documents; the reconcile
/// diff registers new paths and tombstones vanished ones.
#[derive(Debug, Clone)]
pub struct LocalDirBinding {
    pub workspace_id: String,
    pub owner_user_id: String,
    pub path: String,
}

/// ADR-0015 §4: query-entry reconcile outcome counts. `recompiled` covers both
/// freshly-enqueued rebuilds and deduped cases where an in-flight task picks up
/// the refreshed object; `deleted` counts tombstoned sources.
#[derive(Debug, Clone, Default)]
pub struct LocalSourceScanReport {
    pub bound: usize,
    pub clean: usize,
    pub refingerprinted: usize,
    pub recompiled: usize,
    /// Documents registered by the directory diff (new files appearing under
    /// a mounted directory).
    pub added: usize,
    pub deleted: usize,
    pub failed: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DocumentUploadMutationOutcome {
    Updated,
    NotFound,
    StatusConflict(DocumentStatus),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DocumentUploadQueueOutcome {
    Queued { task_inserted: bool },
    NotFound,
    StatusConflict(DocumentStatus),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DocumentDeletionOutcome {
    Queued { task_inserted: bool },
    AlreadyDeleting { task_inserted: bool },
    AlreadyDeleted,
    NotFound,
}

/// Workspace binding version facts (chat-first W2d snapshot §4.4).
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct WorkspaceBindingVersion {
    pub binding_id: String,
    pub artifact_id: String,
    pub parse_version: Option<String>,
}

#[derive(Debug, Clone)]
pub struct DocumentScopeState {
    pub document_id: Uuid,
    pub status: DocumentStatus,
}

/// One `doc_facet` row (MAX(p) per axis:label) for grouping input.
#[derive(Debug, Clone)]
pub struct DocumentFacetLabelRow {
    pub doc_id: Uuid,
    pub axis: String,
    pub label: String,
    pub p: f64,
}
