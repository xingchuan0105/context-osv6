use async_trait::async_trait;
use contracts::auth_runtime::{AuthContext, UserId, SubjectKind};
use avrag_retrieval_data_plane::{
    DocumentIndexBatch, RetrievalDataPlane, RetrievalReadPort, ScoredChunk,
    TextDenseSearchRequest, TextChunkIndexRecord,
};
use uuid::Uuid;

struct StubDataPlane;

#[async_trait]
impl RetrievalReadPort for StubDataPlane {
    async fn search_text_dense(
        &self,
        _request: TextDenseSearchRequest,
    ) -> anyhow::Result<Vec<ScoredChunk>> {
        Ok(Vec::new())
    }

    async fn search_bm25(
        &self,
        _request: avrag_retrieval_data_plane::Bm25SearchRequest,
    ) -> anyhow::Result<avrag_retrieval_data_plane::Bm25SearchOutput> {
        Ok(avrag_retrieval_data_plane::Bm25SearchOutput {
            chunks: Vec::new(),
            trace: avrag_retrieval_data_plane::Bm25SearchTrace {
                backend: "stub".to_string(),
                raw_hit_count: 0,
                hydrated_hit_count: 0,
                fallback_reason: None,
            },
        })
    }

    async fn search_multimodal(
        &self,
        _request: avrag_retrieval_data_plane::MultimodalSearchRequest,
    ) -> anyhow::Result<Vec<ScoredChunk>> {
        Ok(Vec::new())
    }
}

#[async_trait]
impl RetrievalDataPlane for StubDataPlane {
    async fn ensure_schema(&self) -> anyhow::Result<()> {
        Ok(())
    }

    async fn replace_document_index(
        &self,
        _batch: DocumentIndexBatch,
    ) -> anyhow::Result<avrag_retrieval_data_plane::IndexWriteReport> {
        Ok(avrag_retrieval_data_plane::IndexWriteReport {
            text_chunk_count: 0,
        })
    }

    async fn delete_document_index(
        &self,
        _auth: &AuthContext,
        _document_id: Uuid,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    async fn replace_document_facets(
        &self,
        _batch: avrag_retrieval_data_plane::DocumentFacetBatch,
    ) -> anyhow::Result<()> {
        Ok(())
    }

    async fn facet_reuse_candidates(
        &self,
        _owner_user_id: UserId,
        _document_id: Uuid,
    ) -> anyhow::Result<Vec<avrag_retrieval_data_plane::FacetReuseRow>> {
        Ok(Vec::new())
    }
}

fn auth_context() -> AuthContext {
    AuthContext::new(UserId::from(Uuid::from_u128(1)), SubjectKind::System)
}

#[test]
fn document_index_batch_roundtrip_text_only() {
    let batch = DocumentIndexBatch {
        owner_user_id: UserId::from(Uuid::from_u128(10)),
        workspace_id: None,
        document_id: Uuid::from_u128(11),
        parse_run_id: Uuid::from_u128(12),
        doc_version: 1,
        text_chunks: vec![TextChunkIndexRecord {
            chunk_id: Uuid::from_u128(13),
            content: "figure caption".to_string(),
            page: Some(1),
            chunk_type: "page_raster".to_string(),
            parser_backend: Some("paddle".to_string()),
            source_locator: None,
            body_offset: Some(0),
            body_len: Some(14),
        }],
    };

    let encoded = serde_json::to_value(&batch).unwrap();
    let decoded: DocumentIndexBatch = serde_json::from_value(encoded).unwrap();

    assert_eq!(decoded.text_chunks.len(), 1);
    assert_eq!(decoded.text_chunks[0].content, "figure caption");
}

#[tokio::test]
async fn default_graph_search_fails_with_explicit_adapter_message() {
    let data_plane = StubDataPlane;
    let error = data_plane
        .search_graph(avrag_retrieval_data_plane::GraphSearchRequest {
            auth: auth_context(),
            doc_ids: None,
            entity_names: Vec::new(),
            relation_hints: Vec::new(),
            relation_limit: 5,
            supporting_chunk_limit: 5,
            query_entities: Vec::new(),
            query_entity_vectors: Vec::new(),
            hop_limit: 1,
            fan_out_limit: 5,
            owner_user_id: "org-1".to_string(),
        })
        .await
        .unwrap_err();

    let message = error.to_string();
    assert!(message.contains("search_graph"));
    assert!(message.contains("not implemented"));
}

#[test]
fn scored_chunk_new_text_defaults_to_text_chunk_type() {
    let chunk_id = Uuid::from_u128(20);
    let doc_id = Uuid::from_u128(21);
    let chunk = ScoredChunk::new_text(
        chunk_id,
        doc_id,
        "dense hit".to_string(),
        0.91,
        "text_dense".to_string(),
        Some(3),
    );

    assert_eq!(chunk.chunk_id, chunk_id);
    assert_eq!(chunk.doc_id, doc_id);
    assert_eq!(chunk.chunk_type, "text");
    assert_eq!(chunk.source, "text_dense");
    assert_eq!(chunk.page, Some(3));
}

#[test]
fn scored_chunk_with_metadata_preserves_parser_backend_and_locator() {
    let chunk = ScoredChunk::new_text(
        Uuid::from_u128(30),
        Uuid::from_u128(31),
        "figure caption".to_string(),
        0.75,
        "multimodal_dense".to_string(),
        Some(2),
    )
    .with_metadata(
        "page_raster".to_string(),
        Some("paddle".to_string()),
        Some(serde_json::json!({"page": 2, "bbox": [0, 0, 100, 100]})),
    );

    assert_eq!(chunk.chunk_type, "page_raster");
    assert_eq!(chunk.parser_backend.as_deref(), Some("paddle"));
    assert_eq!(
        chunk.source_locator.as_ref().and_then(|v| v.get("page")),
        Some(&serde_json::json!(2))
    );
}

#[tokio::test]
async fn write_methods_are_required_and_callable_on_full_data_plane() {
    let data_plane = StubDataPlane;
    let auth = auth_context();

    data_plane.ensure_schema().await.expect("ensure_schema");
    data_plane
        .replace_document_index(DocumentIndexBatch {
            owner_user_id: auth.user_id(),
            workspace_id: None,
            document_id: Uuid::from_u128(50),
            parse_run_id: Uuid::from_u128(51),
            doc_version: 1,
            text_chunks: Vec::new(),
        })
        .await
        .expect("replace_document_index");
    data_plane
        .delete_document_index(&auth, Uuid::from_u128(50))
        .await
        .expect("delete_document_index");
    data_plane
        .replace_document_facets(avrag_retrieval_data_plane::DocumentFacetBatch {
            owner_user_id: auth.user_id(),
            workspace_id: None,
            document_id: Uuid::from_u128(50),
            parse_run_id: Uuid::from_u128(51),
            chunks: vec![avrag_retrieval_data_plane::ChunkFacetWrite {
                chunk_id: Uuid::from_u128(52),
                body_offset: 0,
                body_len: 10,
                text_sha256: "sha".to_string(),
                judgments: vec![avrag_retrieval_data_plane::FacetJudgment {
                    axis: "subject".to_string(),
                    label: "person".to_string(),
                    p: 0.9,
                }],
            }],
        })
        .await
        .expect("replace_document_facets");
    assert!(
        data_plane
            .facet_reuse_candidates(auth.user_id(), Uuid::from_u128(50))
            .await
            .expect("facet_reuse_candidates")
            .is_empty()
    );
}

#[test]
fn index_write_report_default_is_zero_counts() {
    let report = avrag_retrieval_data_plane::IndexWriteReport::default();

    assert_eq!(report.text_chunk_count, 0);
}
