use contracts::auth_runtime::AuthContext;
use ingestion::{DocumentIr, IngestionError, IngestionTask};
use tracing::info;
use uuid::Uuid;

use super::helpers::ParseRunOutputs;
use super::processor::PgTaskProcessor;

#[derive(Debug, Default, Clone)]
pub(crate) struct ParseRunState {
    pub(crate) document_ir: Option<DocumentIr>,
    pub(crate) validation_warnings: Vec<ingestion::DocumentIrValidationIssue>,
    pub(crate) outputs: ParseRunOutputs,
}

pub(crate) struct IngestionPipelineMetrics {
    pub(crate) processed_chunk_count: usize,
}

mod facet;
mod index;
mod materialize;
mod parse;

use facet::stage_compile_facets;
use index::stage_build_and_replace_retrieval_index;
use materialize::stage_materialize_chunks_assets_profile;
use parse::{stage_parse_and_validate_ir, stage_project_document_ir};

/// D1: best-effort `documents.pipeline_*` progress write — the sources panel
/// reads it; a lost lease or terminal flip makes the write a no-op by
/// construction (repo guard), never a pipeline failure.
pub(crate) async fn report_pipeline_stage(
    processor: &PgTaskProcessor,
    task: &IngestionTask,
    context: &AuthContext,
    document_id: Uuid,
    stage: &str,
    done: Option<i32>,
    total: Option<i32>,
) {
    match processor
        .storage
        .repo
        .documents()
        .update_document_pipeline_stage(
            context,
            document_id,
            &task.task_id,
            task.lock_token.as_deref(),
            stage,
            done,
            total,
        )
        .await
    {
        Ok(_) => {}
        Err(error) => {
            tracing::warn!(
                document_id = %document_id,
                stage,
                error = %error,
                "pipeline stage report failed (non-fatal)"
            );
        }
    }
}

pub(crate) struct RunDocumentPipelineParams<'a> {
    pub(crate) task: &'a IngestionTask,
    pub(crate) context: &'a AuthContext,
    pub(crate) workspace_id: Option<Uuid>,
    pub(crate) document_id: Uuid,
    pub(crate) parse_run_id: Uuid,
    pub(crate) bytes: &'a [u8],
    pub(crate) filename: &'a str,
    pub(crate) route_decision: &'a ingestion::parser::ParseRouteDecision,
}

pub(crate) async fn run_document_pipeline(
    processor: &PgTaskProcessor,
    params: RunDocumentPipelineParams<'_>,
    parse_run_state: &mut ParseRunState,
) -> Result<IngestionPipelineMetrics, IngestionError> {
    let RunDocumentPipelineParams {
        task,
        context,
        workspace_id,
        document_id,
        parse_run_id,
        bytes,
        filename,
        route_decision,
    } = params;

    let pipeline_started = std::time::Instant::now();

    // Stage 1 — parse + validate
    report_pipeline_stage(
        processor, task, context, document_id, "parse_validate", None, None,
    )
    .await;
    let stage_started = std::time::Instant::now();
    info!(
        stage = "parse_validate",
        document_id = %document_id,
        filename = %filename,
        attempt_count = task.attempt_count,
        "ingestion stage begin"
    );
    let document_ir = stage_parse_and_validate_ir(
        bytes,
        filename,
        document_id,
        route_decision,
        parse_run_state,
    )
    .await?;
    info!(
        stage = "parse_validate",
        filename = %filename,
        document_id = %document_id,
        attempt_count = task.attempt_count,
        blocks = document_ir.blocks.len(),
        assets = document_ir.assets.len(),
        elapsed_ms = stage_started.elapsed().as_millis(),
        "ingestion stage done"
    );

    // Stage 2 — project IR blocks
    report_pipeline_stage(
        processor, task, context, document_id, "ir_project", None, None,
    )
    .await;
    let stage_started = std::time::Instant::now();
    info!(
        stage = "ir_project",
        document_id = %document_id,
        filename = %filename,
        attempt_count = task.attempt_count,
        "ingestion stage begin"
    );
    stage_project_document_ir(
        processor,
        task,
        context,
        workspace_id,
        document_id,
        parse_run_id,
        &document_ir,
    )
    .await?;
    info!(
        stage = "ir_project",
        filename = %filename,
        document_id = %document_id,
        attempt_count = task.attempt_count,
        blocks = document_ir.blocks.len(),
        elapsed_ms = stage_started.elapsed().as_millis(),
        "ingestion stage done"
    );

    // Stage 3 — chunks + assets (document conversion output)
    report_pipeline_stage(
        processor, task, context, document_id, "materialize", None, None,
    )
    .await;
    let stage_started = std::time::Instant::now();
    info!(
        stage = "materialize",
        document_id = %document_id,
        filename = %filename,
        attempt_count = task.attempt_count,
        "ingestion stage begin"
    );
    let materialize = stage_materialize_chunks_assets_profile(
        processor,
        task,
        context,
        workspace_id,
        document_id,
        parse_run_id,
        filename,
        &document_ir,
        parse_run_state,
    )
    .await?;
    info!(
        stage = "materialize",
        filename = %filename,
        document_id = %document_id,
        attempt_count = task.attempt_count,
        processed_chunk_count = materialize.processed_chunk_count,
        elapsed_ms = stage_started.elapsed().as_millis(),
        "ingestion stage done"
    );

    // Canonical body coordinates for every body chunk: the stored body is the
    // chunk texts joined by "\n\n"; offsets are character offsets into that
    // join. Shared by the lexical index rows and the facet reuse key.
    let spans = facet::body_spans(materialize.chunks.iter().map(|c| c.content.as_str()));

    // Facet reuse rows must be read BEFORE the index replace: deleting
    // rag_text_chunks cascades into chunk_facet (FK ON DELETE CASCADE), so a
    // post-index lookup would always come back empty.
    let prior_facets = match &processor.storage.retrieval_data_plane {
        Some(plane) => plane
            .facet_reuse_candidates(context.user_id(), document_id)
            .await
            .map_err(|e| {
                IngestionError::index(format!("facet reuse lookup failed: {e}"))
            })?,
        None => Vec::new(),
    };

    // Stage 4 — lexical retrieval index replace
    report_pipeline_stage(processor, task, context, document_id, "index", None, None).await;
    let stage_started = std::time::Instant::now();
    info!(
        stage = "index",
        document_id = %document_id,
        filename = %filename,
        attempt_count = task.attempt_count,
        "ingestion stage begin"
    );
    stage_build_and_replace_retrieval_index(
        processor,
        task,
        context,
        workspace_id,
        document_id,
        parse_run_id,
        &materialize,
        &spans,
        parse_run_state,
    )
    .await?;
    info!(
        stage = "index",
        filename = %filename,
        document_id = %document_id,
        attempt_count = task.attempt_count,
        elapsed_ms = stage_started.elapsed().as_millis(),
        "ingestion stage done"
    );

    // Stage 5 — Jev facet compile: one noul bundle per body chunk into
    // `chunk_facet`; `doc_facet` rebuilds as MAX(p). Fail-stop (ADR-0012 §2.2).
    report_pipeline_stage(
        processor,
        task,
        context,
        document_id,
        "facet_compile",
        Some(0),
        Some(materialize.chunks.len() as i32),
    )
    .await;
    let stage_started = std::time::Instant::now();
    info!(
        stage = "facet_compile",
        document_id = %document_id,
        filename = %filename,
        attempt_count = task.attempt_count,
        "ingestion stage begin"
    );
    stage_compile_facets(
        processor,
        task,
        context,
        workspace_id,
        document_id,
        parse_run_id,
        &materialize.chunks,
        &spans,
        &document_ir,
        prior_facets,
    )
    .await?;
    info!(
        stage = "facet_compile",
        filename = %filename,
        document_id = %document_id,
        attempt_count = task.attempt_count,
        elapsed_ms = stage_started.elapsed().as_millis(),
        total_elapsed_ms = pipeline_started.elapsed().as_millis(),
        "ingestion stage done"
    );

    let body_chunks = materialize.chunks.len();
    let multimodal_chunks = materialize.stored_multimodal_chunks.len();
    info!(
        stage = "terminal",
        document_id = %document_id,
        filename = %filename,
        attempt_count = task.attempt_count,
        body_chunks,
        multimodal_chunks,
        processed_chunk_count = materialize.processed_chunk_count,
        "ingestion terminal integrity check"
    );

    if materialize.processed_chunk_count == 0 {
        tracing::error!(
            stage = "terminal",
            document_id = %document_id,
            filename = %filename,
            body_chunks,
            multimodal_chunks,
            "refusing completed: zero indexed chunks"
        );
        return Err(IngestionError::empty_index(
            document_id,
            format!("refusing to complete ingestion for {filename}: zero indexed chunks"),
        ));
    }

    // materialize.processed_chunk_count is max(body, multimodal); both counts are logged above
    // so ops can see which side is empty when only one modality is present.
    debug_assert_eq!(
        materialize.processed_chunk_count,
        body_chunks.max(multimodal_chunks),
        "processed_chunk_count must match max(body, multimodal)"
    );

    // Dual-assert: PG body/multimodal counts must match materialize before status flip.
    // StateSink also re-checks has_content; this catches partial persist mismatches early.
    let (pg_body, pg_multimodal) = processor
        .storage
        .repo
        .documents()
        .document_ingest_content_counts(context, document_id)
        .await
        .map_err(crate::ingestion_guard::from_storage_error)?;
    let pg_body_usize = usize::try_from(pg_body).unwrap_or(0);
    let pg_multimodal_usize = usize::try_from(pg_multimodal).unwrap_or(0);
    info!(
        stage = "terminal",
        document_id = %document_id,
        filename = %filename,
        attempt_count = task.attempt_count,
        body_chunks,
        multimodal_chunks,
        pg_body_chunks = pg_body,
        pg_multimodal_chunks = pg_multimodal,
        "ingestion terminal materialize vs PG dual-check"
    );
    if pg_body_usize != body_chunks || pg_multimodal_usize != multimodal_chunks {
        tracing::error!(
            stage = "terminal",
            document_id = %document_id,
            filename = %filename,
            body_chunks,
            multimodal_chunks,
            pg_body_chunks = pg_body,
            pg_multimodal_chunks = pg_multimodal,
            "materialize counts disagree with PG before completed"
        );
        return Err(IngestionError::empty_index(
            document_id,
            format!(
                "refusing completed for {filename}: materialize body={body_chunks} multimodal={multimodal_chunks} vs PG body={pg_body} multimodal={pg_multimodal}"
            ),
        ));
    }
    if pg_body == 0 && pg_multimodal == 0 {
        return Err(IngestionError::empty_index(
            document_id,
            format!("refusing completed for {filename}: PG has no body or multimodal chunks"),
        ));
    }

    Ok(IngestionPipelineMetrics {
        processed_chunk_count: materialize.processed_chunk_count,
    })
}
