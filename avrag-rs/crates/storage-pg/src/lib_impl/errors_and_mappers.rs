use super::*;
pub fn generate_plaintext_api_key() -> String {
    format!("sk_{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple())
}

pub fn hash_api_key(value: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(value.as_bytes());
    hex::encode(hasher.finalize())
}

#[derive(Debug, Error)]
pub enum PgStorageError {
    #[error("authorization failure: {0}")]
    Auth(#[from] AuthError),
    #[error("postgres error: {0}")]
    Sqlx(#[from] sqlx::Error),
    #[error("migration error: {0}")]
    Migration(#[from] sqlx::migrate::MigrateError),
    #[error("serialization error: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("{0}")]
    NotFound(String),
    /// Caller-supplied identifiers exist but violate a domain rule (e.g.
    /// truncating at a non-user message). Maps to AppError::validation.
    #[error("{1}")]
    Validation(&'static str, String),
}

#[derive(Debug, Clone)]
pub struct DocumentTaskSeed {
    pub document_id: String,
    pub owner_user_id: String,
    pub workspace_id: Option<String>,
    pub filename: String,
    pub mime_type: String,
    pub file_size: u64,
    pub object_path: String,
    pub status: DocumentStatus,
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DocumentCleanupTaskCompletionOutcome {
    Completed,
    LeaseLost,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DocumentCleanupTaskFailureOutcome {
    Requeued,
    DeadLettered,
    LeaseLost,
}

#[derive(Debug, Clone)]
pub struct DocumentCleanupTask {
    pub task_id: Uuid,
    pub owner_user_id: Uuid,
    pub workspace_id: Option<Uuid>,
    pub document_id: Uuid,
    pub requested_by: Option<Uuid>,
    pub idempotency_key: String,
    pub payload: serde_json::Value,
    pub lock_token: Option<Uuid>,
    pub attempt_count: i32,
    pub max_attempts: i32,
}

#[derive(Debug, Clone)]
pub struct DocumentCleanupTargets {
    pub owner_user_id: Uuid,
    pub workspace_id: Option<Uuid>,
    pub document_id: Uuid,
    pub status: DocumentStatus,
    pub object_path: Option<String>,
    pub asset_storage_paths: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct DocumentUploadValidation {
    pub upload_size_bytes: Option<u64>,
    pub upload_sha256: Option<String>,
    pub upload_validated_at: Option<DateTime<Utc>>,
    pub upload_validation_error: Option<String>,
}

#[derive(Debug, Clone)]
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

/// One `doc_facet` row (axis:label + MAX(p)) feeding the source-grouping input.
#[derive(Debug, Clone)]
pub struct DocumentFacetLabelRow {
    pub doc_id: Uuid,
    pub axis: String,
    pub label: String,
    pub p: f64,
}

pub use common::IndexedChunk;

pub fn map_notebook(row: PgRow) -> Result<Workspace, PgStorageError> {
    let id: Uuid = row.try_get("id")?;
    let owner_user_id: Uuid = row.try_get("owner_user_id")?;
    let owner_id: Option<Uuid> = row.try_get("owner_id")?;
    let title: String = row.try_get("title")?;
    let description: String = row.try_get("description")?;
    let created_at: DateTime<Utc> = row.try_get("created_at")?;
    let updated_at: DateTime<Utc> = row.try_get("updated_at")?;
    let document_count: i64 = row.try_get("document_count").unwrap_or(0);
    let status_summary_json: serde_json::Value = row
        .try_get("status_summary")
        .unwrap_or_else(|_| serde_json::json!({}));
    let status_summary: std::collections::HashMap<String, i64> =
        serde_json::from_value(status_summary_json).unwrap_or_default();
    let shared: bool = row.try_get("shared").unwrap_or(false);
    let last_active_at: Option<DateTime<Utc>> = row.try_get("last_active_at").ok();
    Ok(Workspace {
        id: id.to_string(),
        owner_user_id: owner_user_id.to_string(),
        owner_id: owner_id.map(|value| value.to_string()).unwrap_or_default(),
        name: title.clone(),
        title,
        description,
        created_at: created_at.to_rfc3339(),
        updated_at: updated_at.to_rfc3339(),
        last_active_at: last_active_at
            .map(|value| value.to_rfc3339())
            .unwrap_or_else(|| updated_at.to_rfc3339()),
        document_count,
        status_summary,
        shared,
    })
}

pub fn map_document(row: PgRow) -> Result<Document, PgStorageError> {
    let id: Uuid = row.try_get("id")?;
    let owner_user_id: Uuid = row.try_get("owner_user_id")?;
    let workspace_id: Option<Uuid> = row.try_get("workspace_id")?;
    let file_name: String = row.try_get("file_name")?;
    let mime_type: Option<String> = row.try_get("mime_type")?;
    let file_size: i64 = row.try_get("file_size")?;
    let origin: String = row.try_get("origin")?;
    let status: String = row.try_get("status")?;
    let pipeline_stage: Option<String> = row.try_get("pipeline_stage")?;
    let pipeline_done: Option<i32> = row.try_get("pipeline_done")?;
    let pipeline_total: Option<i32> = row.try_get("pipeline_total")?;
    let chunk_count: i32 = row.try_get("chunk_count")?;
    let created_at: DateTime<Utc> = row.try_get("created_at")?;
    let updated_at: DateTime<Utc> = row.try_get("updated_at")?;
    Ok(Document {
        id: id.to_string(),
        owner_user_id: owner_user_id.to_string(),
        workspace_id: workspace_id.map(|value| value.to_string()),
        owner_id: String::new(),
        file_name,
        mime_type: mime_type.unwrap_or_default(),
        file_size: u64::try_from(file_size).unwrap_or_default(),
        origin,
        status: parse_document_status(&status),
        pipeline_stage,
        pipeline_done: pipeline_done.map(|v| u32::try_from(v).unwrap_or(0)),
        pipeline_total: pipeline_total.map(|v| u32::try_from(v).unwrap_or(0)),
        chunk_count: usize::try_from(chunk_count).unwrap_or_default(),
        created_at: created_at.to_rfc3339(),
        updated_at: updated_at.to_rfc3339(),
    })
}

pub fn map_session(row: PgRow) -> Result<ChatSession, PgStorageError> {
    let id: Uuid = row.try_get("id")?;
    let owner_user_id: Uuid = row.try_get("owner_user_id")?;
    let workspace_id: Option<Uuid> = row.try_get("workspace_id")?;
    let workspace_name: Option<String> = row.try_get("workspace_name")?;
    let title: Option<String> = row.try_get("title")?;
    let agent_type: String = row.try_get("agent_type")?;
    let model_role: String = row.try_get("model_role")?;
    let pinned: bool = row.try_get("pinned").unwrap_or(false);
    let created_at: DateTime<Utc> = row.try_get("created_at")?;
    let updated_at: DateTime<Utc> = row.try_get("updated_at")?;
    Ok(ChatSession {
        id: id.to_string(),
        owner_user_id: owner_user_id.to_string(),
        scope_kind: if workspace_id.is_some() {
            contracts::workspaces::ConversationScopeKind::Workspace
        } else {
            contracts::workspaces::ConversationScopeKind::Personal
        },
        workspace_id: workspace_id.map(|value| value.to_string()),
        workspace_name,
        title,
        agent_type,
        model_role,
        pinned,
        created_at: created_at.to_rfc3339(),
        updated_at: updated_at.to_rfc3339(),
    })
}

pub fn map_message(row: PgRow) -> Result<ChatMessage, PgStorageError> {
    let citations_value: serde_json::Value = row.try_get("citations")?;
    let citations = serde_json::from_value::<Vec<Citation>>(citations_value)?;
    let created_at: DateTime<Utc> = row.try_get("created_at")?;
    let session_id: Uuid = row.try_get("session_id")?;
    let role: String = row.try_get("role")?;
    let content: String = row.try_get("content")?;
    let answer_blocks_value: serde_json::Value =
        row.try_get("answer_blocks").unwrap_or_else(|_| json!([]));
    let answer_blocks = if role == "assistant" {
        let parsed =
            serde_json::from_value::<Vec<contracts::chat::AnswerBlock>>(answer_blocks_value)
                .unwrap_or_default();
        if parsed.is_empty() {
            common::answer_blocks_from_rendered_answer(&content, &citations)
        } else {
            parsed
        }
    } else {
        Vec::new()
    };
    let tool_results_value: serde_json::Value =
        row.try_get("tool_results").unwrap_or_else(|_| json!([]));
    let tool_results = serde_json::from_value::<Vec<contracts::ToolResult>>(tool_results_value)
        .unwrap_or_default()
        .into_iter()
        .map(Into::into)
        .collect();
    let turn_metadata_value: serde_json::Value =
        row.try_get("turn_metadata").unwrap_or_else(|_| json!({}));
    let turn_metadata = if turn_metadata_value.is_null()
        || turn_metadata_value
            .as_object()
            .is_some_and(|m| m.is_empty())
    {
        None
    } else {
        Some(turn_metadata_value)
    };
    let resolved_query: Option<String> = row.try_get("resolved_query").ok().flatten();
    Ok(ChatMessage {
        id: row.try_get("id")?,
        session_id: session_id.to_string(),
        role,
        content,
        answer_blocks,
        agent_id: row.try_get("agent_id").ok(),
        agent_name: row.try_get("agent_name").ok(),
        agent_icon: row.try_get("agent_icon").ok(),
        citations,
        tool_results,
        turn_metadata,
        resolved_query,
        created_at: created_at.to_rfc3339(),
    })
}

pub fn map_api_key(row: PgRow) -> Result<ApiKeyRow, PgStorageError> {
    let id: Uuid = row.try_get("id")?;
    let owner_user_id: Uuid = row.try_get("owner_user_id")?;
    let workspace_id: Option<Uuid> = row.try_get("workspace_id").ok().flatten();
    let created_by: Option<Uuid> = row.try_get("created_by").ok().flatten();
    let created_at: DateTime<Utc> = row.try_get("created_at")?;
    let updated_at: DateTime<Utc> = row.try_get("updated_at")?;
    let expires_at: Option<DateTime<Utc>> = row.try_get("expires_at").ok().flatten();
    let last_used_at: Option<DateTime<Utc>> = row.try_get("last_used_at").ok().flatten();
    let permissions = row
        .try_get::<Vec<String>, _>("permissions")
        .unwrap_or_else(|_| vec!["query".to_string()]);
    Ok(ApiKeyRow {
        id: id.to_string(),
        owner_user_id: owner_user_id.to_string(),
        workspace_id: workspace_id
            .map(|value| value.to_string())
            .unwrap_or_default(),
        key_prefix: row.try_get("key_prefix")?,
        name: row.try_get("name")?,
        permissions,
        rate_limit_rpm: u32::try_from(row.try_get::<i32, _>("rate_limit_rpm")?).unwrap_or(60),
        expires_at: expires_at.map(|value| value.to_rfc3339()),
        last_used_at: last_used_at.map(|value| value.to_rfc3339()),
        is_active: row.try_get("is_active")?,
        created_by: created_by
            .map(|value| value.to_string())
            .unwrap_or_default(),
        created_at: created_at.to_rfc3339(),
        updated_at: updated_at.to_rfc3339(),
    })
}

pub fn map_notification(row: PgRow) -> Result<NotificationRow, PgStorageError> {
    let id: Uuid = row.try_get("id")?;
    let owner_user_id: Uuid = row.try_get("owner_user_id")?;
    let user_id: Uuid = row.try_get("user_id")?;
    let data_value: serde_json::Value = row.try_get("data")?;
    let data = match data_value {
        serde_json::Value::Object(map) => map.into_iter().collect(),
        _ => Default::default(),
    };
    let created_at: DateTime<Utc> = row.try_get("created_at")?;
    let updated_at: DateTime<Utc> = row.try_get("updated_at")?;
    let read_at: Option<DateTime<Utc>> = row.try_get("read_at").ok().flatten();
    Ok(NotificationRow {
        id: id.to_string(),
        owner_user_id: owner_user_id.to_string(),
        user_id: user_id.to_string(),
        event_type: row.try_get("event_type")?,
        title: row.try_get("title")?,
        body: row.try_get("body")?,
        data,
        read_at: read_at.map(|value| value.to_rfc3339()),
        created_at: created_at.to_rfc3339(),
        updated_at: updated_at.to_rfc3339(),
    })
}

pub fn map_feedback(row: PgRow) -> Result<FeedbackRow, PgStorageError> {
    let id: Uuid = row.try_get("id")?;
    let owner_user_id: Uuid = row.try_get("owner_user_id")?;
    let created_at: DateTime<Utc> = row.try_get("created_at")?;
    Ok(FeedbackRow {
        id: id.to_string(),
        owner_user_id: owner_user_id.to_string(),
        user_id: owner_user_id.to_string(),
        kind: row.try_get("kind")?,
        message: row.try_get("message")?,
        page_url: row.try_get("page_url")?,
        locale: row.try_get("locale")?,
        app_version: row.try_get("app_version")?,
        created_at: created_at.to_rfc3339(),
    })
}

pub fn map_user_profile(row: PgRow) -> Result<UserProfileRow, PgStorageError> {
    let user_id: Uuid = row.try_get("user_id")?;
    let owner_user_id: Uuid = row.try_get("owner_user_id")?;
    let expertise_domains = json_string_vec(row.try_get("expertise_domains")?);
    let frequently_asked_topics = json_string_vec(row.try_get("frequently_asked_topics")?);
    let inferred_at: DateTime<Utc> = row.try_get("inferred_at")?;
    Ok(UserProfileRow {
        user_id,
        owner_user_id: UserId::from(owner_user_id),
        expertise_domains,
        preferred_answer_style: row.try_get("preferred_answer_style").ok(),
        frequently_asked_topics,
        custom_preferences: row.try_get("custom_preferences")?,
        structured_profile: row
            .try_get("structured_profile")
            .unwrap_or_else(|_| serde_json::json!({})),
        inferred_at,
        inference_version: row.try_get("inference_version")?,
    })
}

pub fn map_indexed_chunk(row: PgRow) -> Result<IndexedChunk, PgStorageError> {
    let chunk_id: Uuid = row.try_get("id")?;
    let doc_id: Uuid = row.try_get("document_id")?;
    let page = row
        .try_get::<Option<i32>, _>("page")
        .ok()
        .flatten()
        .map(i64::from);
    let content: String = row.try_get("content")?;
    let score = row.try_get::<Option<f32>, _>("rank").ok().flatten();
    let metadata = row.try_get("metadata").unwrap_or_else(|_| json!({}));
    Ok(IndexedChunk {
        chunk_id: chunk_id.to_string(),
        doc_id: doc_id.to_string(),
        page,
        content,
        score,
        metadata,
    })
}

pub fn map_document_task_seed(row: PgRow) -> Result<DocumentTaskSeed, PgStorageError> {
    let document_id: Uuid = row.try_get("id")?;
    let owner_user_id: Uuid = row.try_get("owner_user_id")?;
    let workspace_id: Option<Uuid> = row.try_get("workspace_id")?;
    let filename: String = row.try_get("file_name")?;
    let mime_type: Option<String> = row.try_get("mime_type")?;
    let file_size: i64 = row.try_get("file_size")?;
    let object_path: Option<String> = row.try_get("object_path")?;
    let status: String = row.try_get("status")?;
    Ok(DocumentTaskSeed {
        document_id: document_id.to_string(),
        owner_user_id: owner_user_id.to_string(),
        workspace_id: workspace_id.map(|value| value.to_string()),
        filename,
        mime_type: mime_type.unwrap_or_else(|| "application/octet-stream".to_string()),
        file_size: u64::try_from(file_size).unwrap_or_default(),
        object_path: object_path.unwrap_or_default(),
        status: parse_document_status(&status),
    })
}

pub fn map_document_upload_validation(
    row: PgRow,
) -> Result<DocumentUploadValidation, PgStorageError> {
    let upload_size_bytes: Option<i64> = row.try_get("upload_size_bytes")?;
    Ok(DocumentUploadValidation {
        upload_size_bytes: upload_size_bytes.and_then(|value| u64::try_from(value).ok()),
        upload_sha256: row.try_get("upload_sha256")?,
        upload_validated_at: row.try_get("upload_validated_at")?,
        upload_validation_error: row.try_get("upload_validation_error")?,
    })
}

pub fn map_ingestion_task(row: PgRow) -> Result<IngestionTask, PgStorageError> {
    let task_id: Uuid = row.try_get("task_id")?;
    let owner_user_id: Uuid = row.try_get("owner_user_id")?;
    let workspace_id: Option<Uuid> = row.try_get("workspace_id")?;
    let document_id: Uuid = row.try_get("document_id")?;
    let kind: String = row.try_get("kind")?;
    let requested_by: Option<Uuid> = row.try_get("requested_by")?;
    let enqueued_at: DateTime<Utc> = row.try_get("enqueued_at")?;
    let payload: serde_json::Value = row.try_get("payload")?;
    let lock_token: Option<Uuid> = row.try_get("lock_token").ok().flatten();
    Ok(IngestionTask {
        task_id: task_id.to_string(),
        kind: parse_ingestion_kind(&kind),
        owner_user_id: owner_user_id.to_string(),
        workspace_id: workspace_id.map(|value| value.to_string()),
        document_id: document_id.to_string(),
        requested_by: requested_by.map(|value| value.to_string()),
        idempotency_key: row.try_get("idempotency_key")?,
        enqueued_at: enqueued_at.to_rfc3339(),
        payload: serde_json::from_value::<IngestionTaskPayload>(payload)?,
        lock_token: lock_token.map(|value| value.to_string()),
        attempt_count: row.try_get("attempt_count").unwrap_or(0),
        max_attempts: row
            .try_get("max_attempts")
            .unwrap_or(ingestion_types::DEFAULT_MAX_ATTEMPTS),
    })
}

pub fn map_document_cleanup_task(row: PgRow) -> Result<DocumentCleanupTask, PgStorageError> {
    Ok(DocumentCleanupTask {
        task_id: row.try_get("task_id")?,
        owner_user_id: row.try_get("owner_user_id")?,
        workspace_id: row.try_get("workspace_id")?,
        document_id: row.try_get("document_id")?,
        requested_by: row.try_get("requested_by")?,
        idempotency_key: row.try_get("idempotency_key")?,
        payload: row.try_get("payload")?,
        lock_token: row.try_get("lock_token").ok().flatten(),
        attempt_count: row.try_get("attempt_count").unwrap_or(0),
        max_attempts: row.try_get("max_attempts").unwrap_or(5),
    })
}

pub fn build_preview_items(content: &str) -> Vec<ParsedPreviewItem> {
    let mut items = Vec::new();
    for (index, line) in content.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        items.push(ParsedPreviewItem {
            kind: "paragraph".to_string(),
            text: trimmed.to_string(),
            page: 1,
            cursor: index,
        });
    }
    if items.is_empty() {
        items.push(ParsedPreviewItem {
            kind: "paragraph".to_string(),
            text: "Document uploaded but no previewable text was extracted.".to_string(),
            page: 1,
            cursor: 0,
        });
    }
    items
}

pub fn build_summary(content: &str) -> String {
    let compact = content.split_whitespace().collect::<Vec<_>>().join(" ");
    compact.chars().take(180).collect()
}
