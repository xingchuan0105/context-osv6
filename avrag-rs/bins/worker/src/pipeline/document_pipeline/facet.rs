//! Jev facet compile stage (ADR-0012, spec §2.2).
//!
//! Judging unit is the body chunk: one System One call carries 34 topic +
//! 3 safety `noul` questions; raw probabilities persist unthresholded to
//! `chunk_facet`, and `doc_facet` is rebuilt by the data plane as MAX(p).
//! Fail-stop: any Jev or storage error fails the ingestion task — there is
//! no lexical-only degraded path.
//!
//! Re-ingest reuse: a chunk whose (body_offset, body_len, text_sha256) matches
//! a prior `chunk_facet` row reuses its judgments without a Jev call.

use std::collections::BTreeMap;
use std::sync::Arc;

use avrag_llm::{JevClient, JevError, NoulQuestion, TenantContext, UsageObserver};
use avrag_rag_core_ports::{facet_catalog, safety_catalog};
use avrag_retrieval_data_plane::{
    ChunkFacetWrite, DocumentFacetBatch, FacetJudgment, FacetReuseRow,
};
use avrag_storage_pg::IndexedChunk;
use contracts::auth_runtime::AuthContext;
use ingestion::{DocumentIr, IngestionError, IngestionTask};
use sha2::{Digest, Sha256};
use tracing::info;
use uuid::Uuid;

use super::super::processor::PgTaskProcessor;
use crate::ingestion_guard::ensure_ingestion_side_effects_allowed;

/// Label set + noul templates live in the prompt asset; the shared catalog
/// (`rag-core-ports`) parses it once so compile-side and query-side wording
/// can never drift.
///
/// Bounded Jev concurrency: chunks are independent judgments; a large doc
/// would otherwise exceed the task timeout on a sequential loop.
const FACET_CONCURRENCY: usize = 4;

fn text_sha256(text: &str) -> String {
    format!("{:x}", Sha256::digest(text.as_bytes()))
}

/// Body span for one chunk: `(char_offset, char_len)` within the canonical
/// body — the chunk texts joined by `"\n\n"` (2-char separator).
pub(crate) fn body_spans<'a>(texts: impl Iterator<Item = &'a str>) -> Vec<(i64, i64)> {
    let mut offset = 0i64;
    texts
        .map(|text| {
            let len = text.chars().count() as i64;
            let span = (offset, len);
            offset += len + 2;
            span
        })
        .collect()
}

/// Reuse map: `(offset, len, sha256)` → prior judgments for that chunk body.
type ReuseMap = std::collections::HashMap<(i64, i64, String), Vec<FacetJudgment>>;

async fn judge_chunk(
    jev: &JevClient,
    questions: &BTreeMap<String, NoulQuestion>,
    title: &str,
    text: &str,
    seq: usize,
    total: usize,
) -> Result<Vec<FacetJudgment>, JevError> {
    let state = serde_json::json!({
        "title": title,
        "text": text,
        "part": format!("passage {} of {} from the document", seq + 1, total),
    });
    let response = jev.evaluate(state, questions).await?;
    Ok(response
        .answers
        .into_iter()
        .map(|(key, p)| {
            let (axis, label) = key.split_once(':').unwrap_or(("", key.as_str()));
            FacetJudgment {
                axis: axis.to_string(),
                label: label.to_string(),
                p: p as f32,
            }
        })
        .collect())
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn stage_compile_facets(
    processor: &PgTaskProcessor,
    task: &IngestionTask,
    context: &AuthContext,
    workspace_id: Option<Uuid>,
    document_id: Uuid,
    parse_run_id: Uuid,
    chunks: &[IndexedChunk],
    spans: &[(i64, i64)],
    document_ir: &DocumentIr,
    prior_facets: Vec<FacetReuseRow>,
) -> Result<(), IngestionError> {
    // ADR-0012 §2.2 fail-stop: a document without a retrieval data plane can
    // never reach searchable state — surface the config gap, don't mark ready.
    let Some(data_plane) = &processor.storage.retrieval_data_plane else {
        return Err(IngestionError::index(
            "retrieval data plane unavailable: facet compile cannot persist chunk_facet",
        ));
    };
    if chunks.is_empty() {
        return Ok(());
    }

    let jev = processor
        .jev
        .clone()
        .ok_or_else(|| {
            IngestionError::jev_rejected(
                "jev facet compile requires JEV_API_KEY/JEV_BASE_URL; provider unconfigured",
            )
        })?
        .with_document(document_id)
        .with_feature("jev_facet")
        .with_stage("facet_compile");
    let jev = match &processor.metering.task_usage_observer {
        Some(obs) => {
            let observer: Arc<dyn UsageObserver> = obs.clone();
            jev.with_observer(
                observer,
                TenantContext {
                    owner_user_id: context.user_id().into_uuid(),
                    user_id: context
                        .actor_id()
                        .map(|a| a.into_uuid())
                        .unwrap_or_else(|| context.user_id().into_uuid()),
                    api_key_id: match context.subject_kind() {
                        contracts::auth_runtime::SubjectKind::ApiKey => {
                            context.actor_id().map(|a| a.into_uuid())
                        }
                        _ => None,
                    },
                },
            )
        }
        None => jev,
    };

    ensure_ingestion_side_effects_allowed(
        &processor.storage.repo,
        context,
        task,
        document_id,
        "facet compile",
    )
    .await?;

    let catalog = facet_catalog();
    if catalog.labels().is_empty() {
        return Err(IngestionError::internal(
            "facet catalog parsed zero labels from facet-labels.md",
        ));
    }
    let mut questions = catalog.facet_questions();
    // Safety axis rides the same System One call: 34 topic + 3 payload
    // questions per chunk, one request — payload verdicts persist to
    // chunk_facet like any other axis and are consumed at evidence intake.
    questions.extend(safety_catalog().chunk_questions());
    let question_count = questions.len();

    // `prior_facets` was fetched upstream of the index replace (its chunk
    // delete cascades chunk_facet) — see run_document_pipeline.
    let mut reuse: ReuseMap = std::collections::HashMap::new();
    for row in prior_facets {
        reuse
            .entry((row.body_offset, row.body_len, row.text_sha256))
            .or_default()
            .push(FacetJudgment {
                axis: row.axis,
                label: row.label,
                p: row.p,
            });
    }

    let total = chunks.len();
    let title = if document_ir.title.trim().is_empty() {
        "untitled"
    } else {
        document_ir.title.trim()
    };

    // Judge chunks with bounded concurrency; any failure aborts the stage.
    let mut reused_count = 0usize;
    let mut results: Vec<Option<Vec<FacetJudgment>>> = (0..total).map(|_| None).collect();
    let mut join_set = tokio::task::JoinSet::new();
    // D1: throttle panel progress writes — every 8 completed chunks or the
    // last one lands a `documents.pipeline_done` update (best-effort).
    let mut last_reported = 0usize;
    let mut judged = 0usize;
    macro_rules! report_facet_progress {
        () => {{
            let done = reused_count + judged;
            if done.saturating_sub(last_reported) >= 8 || done == total {
                last_reported = done;
                super::report_pipeline_stage(
                    processor,
                    task,
                    context,
                    document_id,
                    "facet_compile",
                    Some(done as i32),
                    Some(total as i32),
                )
                .await;
            }
        }};
    }
    for (seq, chunk) in chunks.iter().enumerate() {
        let sha = text_sha256(&chunk.content);
        let (offset, len) = spans[seq];
        if let Some(judgments) = reuse.get(&(offset, len, sha)) {
            results[seq] = Some(judgments.clone());
            reused_count += 1;
            continue;
        }
        while join_set.len() >= FACET_CONCURRENCY {
            let joined = join_set.join_next().await;
            collect_judgment(joined, &mut results)?;
            judged += 1;
            report_facet_progress!();
        }
        let jev = jev.clone();
        let questions = questions.clone();
        let title = title.to_string();
        let text = chunk.content.clone();
        join_set.spawn(async move {
            (seq, judge_chunk(&jev, &questions, &title, &text, seq, total).await)
        });
    }
    while let Some(joined) = join_set.join_next().await {
        collect_judgment(Some(joined), &mut results)?;
        judged += 1;
        report_facet_progress!();
    }

    let mut writes = Vec::with_capacity(total);
    for (seq, chunk) in chunks.iter().enumerate() {
        let chunk_id = Uuid::parse_str(&chunk.chunk_id)
            .map_err(|e| IngestionError::InvalidId(format!("invalid chunk id: {e}")))?;
        let judgments = results[seq].take().ok_or_else(|| {
            IngestionError::internal(format!("facet judgment missing for chunk seq {seq}"))
        })?;
        if judgments.len() != question_count {
            return Err(IngestionError::internal(format!(
                "facet judgment count {} != question count {} for chunk seq {seq}",
                judgments.len(),
                question_count
            )));
        }
        let (offset, len) = spans[seq];
        writes.push(ChunkFacetWrite {
            chunk_id,
            body_offset: offset,
            body_len: len,
            text_sha256: text_sha256(&chunk.content),
            judgments,
        });
    }

    info!(
        stage = "facet_compile",
        document_id = %document_id,
        chunks = total,
        jev_calls = total - reused_count,
        reused = reused_count,
        "facet compile judged"
    );

    data_plane
        .replace_document_facets(DocumentFacetBatch {
            owner_user_id: context.user_id(),
            workspace_id,
            document_id,
            parse_run_id,
            chunks: writes,
        })
        .await
        .map_err(|e| IngestionError::index(format!("facet write failed: {e}")))
}

fn collect_judgment(
    joined: Option<Result<(usize, Result<Vec<FacetJudgment>, JevError>), tokio::task::JoinError>>,
    results: &mut [Option<Vec<FacetJudgment>>],
) -> Result<(), IngestionError> {
    let Some(Ok((seq, outcome))) = joined else {
        return Err(IngestionError::internal("facet judgment task panicked"));
    };
    match outcome {
        Ok(judgments) => {
            results[seq] = Some(judgments);
            Ok(())
        }
        Err(JevError::Rejected(msg)) => Err(IngestionError::jev_rejected(msg)),
        Err(JevError::Transient(msg)) => Err(IngestionError::index(format!(
            "jev facet call failed: {msg}"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_catalog_emits_one_noul_per_label() {
        // Catalog parsing/wording is owned by rag-core-ports tests; this guard
        // keeps the compile side honest about the 34-label question map.
        let questions = facet_catalog().facet_questions();
        assert_eq!(questions.len(), 34);
        let q = questions.get("subject:person").expect("person question");
        assert!(q.instructions.contains("of this passage"));
        let v = serde_json::to_value(q).unwrap();
        assert_eq!(v["type"], "noul");
    }

    #[test]
    fn body_spans_track_char_offsets_over_joined_body() {
        let texts = ["ab", "中文块", "xyz"];
        let spans = body_spans(texts.iter().copied());
        assert_eq!(spans, vec![(0, 2), (4, 3), (9, 3)]);
        // Slices of the canonical body reconstruct each chunk verbatim.
        let body: Vec<char> = texts.join("\n\n").chars().collect();
        for (text, &(offset, len)) in texts.iter().zip(&spans) {
            let slice: String =
                body[offset as usize..(offset + len) as usize].iter().collect();
            assert_eq!(&slice, text);
        }
    }

    #[test]
    fn jev_error_mapping_keeps_retry_semantics() {
        assert!(JevError::Transient("timeout".into()).is_terminal() == false);
        assert!(JevError::Rejected("401".into()).is_terminal());
        assert!(IngestionError::jev_rejected("bad key").class() == "jev_rejected");
        assert!(!IngestionError::jev_rejected("bad key").is_retryable());
        assert!(IngestionError::index("jev timeout").is_retryable());
    }
}
