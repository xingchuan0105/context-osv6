use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DocumentStatus {
    Pending,
    Enqueueing,
    Queued,
    Processing,
    Completed,
    Failed,
    Deleting,
    Deleted,
    #[serde(rename = "upload_invalid")]
    UploadInvalid,
}

impl DocumentStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Enqueueing => "enqueueing",
            Self::Queued => "queued",
            Self::Processing => "processing",
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::Deleting => "deleting",
            Self::Deleted => "deleted",
            Self::UploadInvalid => "upload_invalid",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateDocumentUploadResponse {
    pub document_id: String,
    pub upload_url: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentStatusResponse {
    pub status: String,
}

/// ADR-0015: result of `workspace.add_local_source` — the file was snapshotted
/// into the workspace and bound to its local path for freshness reconcile.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddLocalSourceResponse {
    pub document_id: String,
    pub path: String,
    pub status: String,
}

/// ADR-0015 §4: query-entry reconcile outcome counts. `recompiled` covers both
/// freshly-enqueued rebuilds and deduped cases where an in-flight task picks up
/// the refreshed object; `deleted` counts tombstoned sources.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LocalSourceScanReport {
    pub bound: usize,
    pub clean: usize,
    pub refingerprinted: usize,
    pub recompiled: usize,
    pub deleted: usize,
    pub failed: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document {
    pub id: String,
    pub owner_user_id: String,
    /// Workspace binding of the artifact when one exists; session-bound
    /// artifacts (chat-first W2) have none. Binding tables are the scope truth.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workspace_id: Option<String>,
    pub owner_id: String,
    pub file_name: String,
    pub mime_type: String,
    pub file_size: u64,
    pub status: String,
    /// Ingestion stage while `status == "processing"` (D1): one of
    /// `parse_validate | ir_project | materialize | index | facet_compile`;
    /// absent once terminal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pipeline_stage: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pipeline_done: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pipeline_total: Option<u32>,
    pub chunk_count: usize,
    pub created_at: String,
    pub updated_at: String,
}

/// `GET /api/v1/documents/{id}/status/stream` 的事件载荷（D2）。
/// `event: snapshot`（订阅即发的当前态）与 `event: status`（PG `doc_status`
/// NOTIFY 透传）共用同一形状；`pipeline_*` 仅在 processing 期间出现。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentStatusEvent {
    pub document_id: String,
    pub status: String,
    #[serde(default)]
    pub pipeline_stage: Option<String>,
    #[serde(default)]
    pub pipeline_done: Option<u32>,
    #[serde(default)]
    pub pipeline_total: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentsResponse {
    pub documents: Vec<Document>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentContentResponse {
    pub content: String,
    pub summary: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateDocumentRequest {
    pub filename: String,
    pub file_size: u64,
    pub mime_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedPreviewItem {
    pub kind: String,
    pub text: String,
    pub page: usize,
    pub cursor: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedPreviewResponse {
    pub items: Vec<ParsedPreviewItem>,
    pub has_more: bool,
    pub next_cursor: usize,
    #[serde(default)]
    pub summary: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceRow {
    pub id: String,
    pub workspace_id: String,
    #[serde(rename = "workspace_name", alias = "workspace_name")]
    pub workspace_name: String,
    pub title: String,
    pub file_name: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourcesResponse {
    pub sources: Vec<SourceRow>,
}

/// One session-bound artifact as seen from its Conversation (chat-first W2).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionFileRow {
    pub binding_id: String,
    pub document_id: String,
    pub file_name: String,
    pub mime_type: String,
    pub file_size: u64,
    pub status: String,
    /// Latest parse run for this artifact (snapshot version fact); absent
    /// before the first parse completes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse_version: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionFilesResponse {
    pub files: Vec<SessionFileRow>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CitationLookupRequest {
    pub session_id: String,
    pub message_id: i64,
    pub citation_id: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CitationLookupResponse {
    #[serde(default)]
    pub doc_name: Option<String>,
    #[serde(default)]
    pub content: Option<String>,
    #[serde(default)]
    pub doc_id: Option<String>,
    #[serde(default)]
    pub chunk_id: Option<String>,
    #[serde(default)]
    pub page: Option<usize>,
    #[serde(default)]
    pub chunk_type: Option<String>,
    #[serde(default)]
    pub asset_id: Option<String>,
    #[serde(default)]
    pub caption: Option<String>,
    #[serde(default)]
    pub image_url: Option<String>,
    #[serde(default)]
    pub parser_backend: Option<String>,
    #[serde(default)]
    pub source_locator: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnswerContextChunk {
    pub chunk_id: String,
    #[serde(default)]
    pub doc_id: Option<String>,
    pub chunk_type: String,
    #[serde(default)]
    pub page: Option<i64>,
    pub text: String,
    #[serde(default)]
    pub asset_id: Option<String>,
    #[serde(default)]
    pub caption: Option<String>,
    #[serde(default)]
    pub image_url: Option<String>,
    #[serde(default)]
    pub parser_backend: Option<String>,
    #[serde(default)]
    pub source_locator: Option<serde_json::Value>,
}
