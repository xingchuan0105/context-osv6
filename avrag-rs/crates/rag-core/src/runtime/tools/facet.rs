//! `facet` op (ADR-0012 §3.2): posting-list lookup over `chunk_facet`.
//!
//! Returns the chunks whose compile-side Jev judgement for `(axis, label)`
//! clears `theta`, ordered by probability desc. Coordinates are canonical-body
//! `(offset, len)` pairs that `doc_read` consumes directly.

use avrag_rag_core_ports::facet_catalog;
use contracts::auth_runtime::AuthContext;
use contracts::{FacetArgs, ToolResult, ToolStatus, ToolTrace};
use uuid::Uuid;

use crate::RagRuntime;

const DEFAULT_LIMIT: usize = 50;

pub async fn run(runtime: &RagRuntime, auth: &AuthContext, args: &serde_json::Value) -> ToolResult {
    let mut normalized = args.clone();
    contracts::normalize_doc_id_alias(&mut normalized);
    let args: FacetArgs = match serde_json::from_value(normalized) {
        Ok(a) => a,
        Err(e) => return super::error_result("facet", format!("invalid args: {e}")),
    };

    let catalog = facet_catalog();
    if !catalog.is_label(&args.axis, &args.label) {
        return super::error_result(
            "facet",
            format!(
                "unknown facet '{}:{}'; axes: {}",
                args.axis,
                args.label,
                catalog
                    .labels()
                    .iter()
                    .map(|l| l.axis.as_str())
                    .collect::<std::collections::BTreeSet<_>>()
                    .into_iter()
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        );
    }

    let doc_ids: Vec<Uuid> = args
        .doc_ids
        .iter()
        .filter_map(|id| Uuid::parse_str(id).ok())
        .collect();
    if doc_ids.is_empty() {
        return ok(
            serde_json::json!({
                "facet": format!("{}:{}", args.axis, args.label),
                "theta": args.theta,
                "n_chunks": 0,
                "chunks": [],
            }),
            0,
            0,
        );
    }

    let limit = args.limit.unwrap_or(DEFAULT_LIMIT as u32) as usize;
    let started = std::time::Instant::now();
    match runtime
        .data_plane
        .facet_postings(auth, &args.axis, &args.label, args.theta, &doc_ids, limit)
        .await
    {
        Ok(rows) => {
            let chunks: Vec<serde_json::Value> = rows
                .iter()
                .map(|r| {
                    serde_json::json!({
                        "chunk_id": r.chunk_id.to_string(),
                        "doc_id": r.doc_id.to_string(),
                        "p": r.p,
                        "offset": r.body_offset,
                        "len": r.body_len,
                        "head": r.head,
                    })
                })
                .collect();
            ok(
                serde_json::json!({
                    "facet": format!("{}:{}", args.axis, args.label),
                    "theta": args.theta,
                    "n_chunks": chunks.len(),
                    "chunks": chunks,
                }),
                rows.len(),
                started.elapsed().as_millis() as u64,
            )
        }
        Err(e) => super::error_result("facet", e.to_string()),
    }
}

fn ok(data: serde_json::Value, hits: usize, elapsed_ms: u64) -> ToolResult {
    ToolResult {
        tool: "facet".to_string(),
        version: "1.0".to_string(),
        status: ToolStatus::Ok,
        data: Some(data),
        trace: Some(ToolTrace {
            elapsed_ms: Some(elapsed_ms),
            raw_hit_count: Some(hits),
            hydrated_hit_count: Some(hits),
            degrade_reason: None,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    use contracts::auth_runtime::{SubjectKind, UserId};

    /// Any data-plane call fails — proves catalog/scope guards run first.
    struct PanickingPlane;

    #[async_trait::async_trait]
    impl avrag_retrieval_data_plane::RetrievalReadPort for PanickingPlane {
        async fn search_bm25(
            &self,
            _: avrag_retrieval_data_plane::Bm25SearchRequest,
        ) -> anyhow::Result<avrag_retrieval_data_plane::Bm25SearchOutput> {
            panic!("data plane must not be reached");
        }
    }

    fn make_runtime() -> RagRuntime {
        RagRuntime::with_data_plane(
            crate::test_doubles::test_rag_config(),
            Arc::new(PanickingPlane) as Arc<dyn avrag_retrieval_data_plane::RetrievalReadPort>,
        )
    }

    fn auth() -> AuthContext {
        AuthContext::new(UserId::new(Uuid::from_u128(9)), SubjectKind::System)
    }

    #[tokio::test]
    async fn unknown_label_rejected_before_data_plane() {
        let res = run(
            &make_runtime(),
            &auth(),
            &serde_json::json!({
                "axis": "subject", "label": "not-a-label",
                "doc_ids": [Uuid::from_u128(1).to_string()],
            }),
        )
        .await;
        assert_eq!(res.status, ToolStatus::Error);
        assert!(res.data.unwrap()["error"]
            .as_str()
            .unwrap()
            .contains("unknown facet"));
    }

    #[tokio::test]
    async fn empty_doc_ids_returns_empty_pool() {
        let res = run(
            &make_runtime(),
            &auth(),
            &serde_json::json!({
                "axis": "subject", "label": "person", "doc_ids": [],
            }),
        )
        .await;
        assert_eq!(res.status, ToolStatus::Ok);
        assert_eq!(res.data.unwrap()["n_chunks"], 0);
    }
}
