use anyhow::Result;
use contracts::auth_runtime::AuthContext;
use avrag_retrieval_data_plane::Bm25SearchRequest;
use contracts::chat::{ChatRequest, DegradeReason, DegradeTraceItem, RagPlan};

use crate::merge::cut_top_k;

use super::planner::{
    build_item_trace_with_total, effective_item_query, item_payload_kind, request_doc_ids,
};
use super::{RagRuntime, TOTAL_CANDIDATE_BUDGET};

impl RagRuntime {
    pub async fn retrieve_bm25_stage(
        &self,
        request: &ChatRequest,
        auth: &AuthContext,
        rag_plan: &RagPlan,
    ) -> Result<(Vec<super::WeightedChunkList>, Vec<DegradeTraceItem>)> {
        self.retrieve_bm25_stage_with_budget(request, auth, rag_plan, TOTAL_CANDIDATE_BUDGET)
            .await
    }

    pub async fn retrieve_bm25_stage_with_budget(
        &self,
        request: &ChatRequest,
        auth: &AuthContext,
        rag_plan: &RagPlan,
        total_candidate_budget: usize,
    ) -> Result<(Vec<super::WeightedChunkList>, Vec<DegradeTraceItem>)> {
        let doc_ids = request_doc_ids(request);
        let item_trace = build_item_trace_with_total(request, rag_plan, total_candidate_budget);
        let mut lists = Vec::new();
        let mut degrade_trace = Vec::new();

        for (item, trace_item) in rag_plan.items.iter().zip(item_trace.iter()) {
            if item_payload_kind(item) != "bm25_terms" || trace_item.recall_budget == 0 {
                continue;
            }

            let effective_query = effective_item_query(item, &request.query);
            match self
                .data_plane
                .search_bm25(Bm25SearchRequest {
                    auth: auth.clone(),
                    query: effective_query,
                    doc_ids: doc_ids.clone(),
                    limit: trace_item.recall_budget,
                })
                .await
            {
                Ok(output) => {
                    if let Some(reason) = output.trace.fallback_reason.as_ref() {
                        degrade_trace.push(DegradeTraceItem {
                            stage: "bm25".to_string(),
                            reason: DegradeReason::Other(format!(
                                "Sparse retrieval fallback: {}",
                                reason
                            )),
                            impact: "Used a fallback sparse retrieval path for one lexical item"
                                .to_string(),
                        });
                    }
                    tracing::info!(
                        lexical_backend = %output.trace.backend,
                        raw_hit_count = output.trace.raw_hit_count,
                        hydrated_hit_count = output.trace.hydrated_hit_count,
                        "bm25_terms retrieval item completed"
                    );
                    lists.push(super::WeightedChunkList {
                        weight: item.priority,
                        chunks: cut_top_k(output.chunks, trace_item.recall_budget),
                    });
                }
                Err(error) => degrade_trace.push(DegradeTraceItem {
                    stage: "bm25".to_string(),
                    reason: DegradeReason::Other(format!("BM25 retrieval failed: {}", error)),
                    impact: "Skipping sparse retrieval for one lexical item".to_string(),
                }),
            }
        }

        Ok((lists, degrade_trace))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use avrag_retrieval_data_plane::ScoredChunk;
    use async_trait::async_trait;
    use avrag_retrieval_data_plane::{Bm25SearchOutput, Bm25SearchTrace};
    use contracts::auth_runtime::{SubjectKind, UserId};
    use contracts::chat::RagPlanItem;
    use std::sync::Arc;
    use uuid::Uuid;

    fn make_request(query: &str) -> ChatRequest {
        ChatRequest {
            query: query.to_string(),
            workspace_id: None,
            session_id: None,
            agent_type: "rag".to_string(),
            capabilities: None,
            client_context: None,
            client_ip: None,
            source_type: None,
            source_token: None,
            doc_scope: Vec::new(),
            messages: Vec::new(),
            stream: false,
            debug: false,
            language: None,
            format_hint: None,
            attachments: Vec::new(),
            turnstile_token: None,
        }
    }

    struct StubRetrievalDataPlane;

    #[async_trait]
    impl avrag_retrieval_data_plane::RetrievalReadPort for StubRetrievalDataPlane {
        async fn search_bm25(
            &self,
            request: Bm25SearchRequest,
        ) -> anyhow::Result<Bm25SearchOutput> {
            assert_eq!(request.query, "exact term");
            Ok(Bm25SearchOutput {
                chunks: vec![ScoredChunk {
                    chunk_id: Uuid::from_u128(42),
                    doc_id: Uuid::from_u128(10_042),
                    content: "chunk-42".to_string(),
                    score: 0.9,
                    source: "stub_bm25".to_string(),
                    page: None,
                    chunk_type: "text".to_string(),
                    asset_id: None,
                    caption: None,
                    image_path: None,
                    parser_backend: None,
                    source_locator: None,
                    parse_run_id: None,
                    cursor: None,
                    member_chunk_ids: vec![],
                }],
                trace: Bm25SearchTrace {
                    backend: "stub".to_string(),
                    raw_hit_count: 1,
                    hydrated_hit_count: 1,
                    fallback_reason: None,
                },
            })
        }
    }

    #[tokio::test]
    async fn runtime_bm25_stage_uses_injected_data_plane() {
        let runtime = RagRuntime::with_data_plane(
            crate::test_doubles::test_rag_config(),
            Arc::new(StubRetrievalDataPlane),
        );
        let request = make_request("fallback query");
        let auth = AuthContext::new(UserId::new(Uuid::from_u128(9)), SubjectKind::System);
        let plan = RagPlan {
            plan_version: "rag-item-v2".to_string(),
            plan_confidence: 0.8,
            clarify_needed: false,
            clarify_message: String::new(),
            items: vec![RagPlanItem {
                priority: 1.0,
                query: None,
                bm25_terms: Some(vec!["exact".to_string(), "term".to_string()]),
                summary: None,
            }],
        };

        let (lists, degrade_trace) = runtime
            .retrieve_bm25_stage_with_budget(&request, &auth, &plan, 5)
            .await
            .unwrap();

        assert!(degrade_trace.is_empty());
        assert_eq!(lists.len(), 1);
        assert_eq!(lists[0].chunks[0].source, "stub_bm25");
    }
}
