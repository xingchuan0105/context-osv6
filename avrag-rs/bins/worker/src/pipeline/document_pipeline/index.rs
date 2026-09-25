use avrag_retrieval_data_plane::{DocumentIndexBatch, TextChunkIndexRecord};
use contracts::auth_runtime::AuthContext;
use ingestion::{IngestionError, IngestionTask};
use uuid::Uuid;

use super::super::processor::PgTaskProcessor;
use crate::indexing::StoredMultimodalChunk;
use crate::ingestion_guard::ensure_ingestion_side_effects_allowed;

use super::ParseRunState;
use super::materialize::MaterializeOutput;

/// Text index records from persisted body chunks (lexical — no vectors).
/// `spans` carries each chunk's canonical body coordinates (char offset/len).
fn build_text_index_records(
    chunks: &[avrag_storage_pg::IndexedChunk],
    spans: &[(i64, i64)],
) -> Result<Vec<TextChunkIndexRecord>, IngestionError> {
    chunks
        .iter()
        .zip(spans.iter())
        .map(|(chunk, &(body_offset, body_len))| {
            let chunk_id = Uuid::parse_str(&chunk.chunk_id)
                .map_err(|error| IngestionError::InvalidId(format!("invalid chunk id: {error}")))?;
            Ok(TextChunkIndexRecord {
                chunk_id,
                content: chunk.content.clone(),
                page: chunk.page,
                chunk_type: metadata_string(&chunk.metadata, "block_type")
                    .or_else(|| metadata_string(&chunk.metadata, "kind"))
                    .unwrap_or_else(|| "body".to_string()),
                parser_backend: metadata_string(&chunk.metadata, "parser_backend"),
                source_locator: metadata_value(&chunk.metadata, "source_locator"),
                body_offset: Some(body_offset),
                body_len: Some(body_len),
            })
        })
        .collect()
}

/// OCR'd figure/page text into the same lexical index (same `chunk_id` as
/// `document_multimodal_chunks` so citation lookup can resolve `asset_id`).
fn build_figure_desc_text_index_records(
    mm_chunks: &[StoredMultimodalChunk],
) -> Vec<TextChunkIndexRecord> {
    mm_chunks
        .iter()
        .filter(|c| {
            let t = c.context_text.trim();
            // Skip empty / placeholder-only raster stubs.
            t.chars().count() >= 24 && !t.starts_with("PDF page")
        })
        .map(|chunk| {
            // Embed figure asset binding in source_locator so lexical hits can
            // populate Citation.asset_id / image_url.
            let mut locator = chunk
                .source_locator
                .clone()
                .unwrap_or_else(|| serde_json::json!({}));
            if let Some(obj) = locator.as_object_mut() {
                obj.insert(
                    "asset_id".to_string(),
                    serde_json::Value::String(chunk.asset_id.to_string()),
                );
                if !chunk.image_path.trim().is_empty() {
                    obj.insert(
                        "image_path".to_string(),
                        serde_json::Value::String(chunk.image_path.clone()),
                    );
                }
                if let Some(cap) = chunk.caption.as_ref().filter(|c| !c.trim().is_empty()) {
                    obj.insert(
                        "caption".to_string(),
                        serde_json::Value::String(cap.clone()),
                    );
                }
                obj.insert(
                    "figure_desc".to_string(),
                    serde_json::Value::Bool(true),
                );
            }
            TextChunkIndexRecord {
                chunk_id: chunk.chunk_id,
                content: chunk.context_text.clone(),
                page: chunk.page,
                chunk_type: if chunk.chunk_type.is_empty() {
                    "figure_desc".to_string()
                } else {
                    format!("figure_desc:{}", chunk.chunk_type)
                },
                parser_backend: Some(chunk.parser_backend.clone()),
                source_locator: Some(locator),
                // figure_desc rows are index-only — not canonical body chunks.
                body_offset: None,
                body_len: None,
            }
        })
        .collect()
}

pub(crate) async fn stage_build_and_replace_retrieval_index(
    processor: &PgTaskProcessor,
    task: &IngestionTask,
    context: &AuthContext,
    workspace_id: Option<Uuid>,
    document_id: Uuid,
    parse_run_id: Uuid,
    materialize: &MaterializeOutput,
    spans: &[(i64, i64)],
    parse_run_state: &mut ParseRunState,
) -> Result<(), IngestionError> {
    // ADR-0012 §2.2 fail-stop: without a retrieval data plane the document
    // cannot be indexed — surface the config gap instead of marking ready.
    let Some(data_plane) = &processor.storage.retrieval_data_plane else {
        return Err(IngestionError::index(
            "retrieval data plane unavailable: lexical index cannot persist chunks",
        ));
    };

    ensure_ingestion_side_effects_allowed(
        &processor.storage.repo,
        context,
        task,
        document_id,
        "retrieval index replace",
    )
    .await?;

    let mut text_index_records = build_text_index_records(&materialize.chunks, spans)?;
    text_index_records.extend(build_figure_desc_text_index_records(
        &materialize.stored_multimodal_chunks,
    ));
    parse_run_state.outputs.indexed_text_chunk_count = text_index_records.len();

    let batch = DocumentIndexBatch {
        owner_user_id: context.user_id(),
        workspace_id,
        document_id,
        parse_run_id,
        doc_version: 1,
        text_chunks: text_index_records,
    };
    let report = data_plane
        .replace_document_index(batch)
        .await
        .map_err(|error| {
            IngestionError::index(format!("retrieval data plane indexing failed: {error}"))
        })?;
    parse_run_state.outputs.indexed_text_chunk_count = report.text_chunk_count;

    Ok(())
}

fn metadata_string(metadata: &serde_json::Value, key: &str) -> Option<String> {
    metadata
        .get(key)
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn metadata_value(metadata: &serde_json::Value, key: &str) -> Option<serde_json::Value> {
    metadata.get(key).cloned().filter(|value| !value.is_null())
}
