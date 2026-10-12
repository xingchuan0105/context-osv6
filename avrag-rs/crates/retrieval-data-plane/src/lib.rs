use async_trait::async_trait;
use contracts::auth_runtime::{AuthContext, UserId};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoredChunk {
    pub chunk_id: Uuid,
    pub doc_id: Uuid,
    pub content: String,
    pub score: f32,
    pub source: String,
    pub page: Option<i64>,
    pub chunk_type: String,
    pub asset_id: Option<Uuid>,
    pub caption: Option<String>,
    pub image_path: Option<String>,
    pub parser_backend: Option<String>,
    pub source_locator: Option<Value>,
    pub parse_run_id: Option<Uuid>,
    /// In-document sequence from ingest `metadata.cursor` (optional; missing → skip adjacent merge).
    #[serde(default)]
    pub cursor: Option<i32>,
    /// Atomic chunk ids in an S+L evidence run (cursor order). Empty ⇒ treat as `[chunk_id]`.
    #[serde(default)]
    pub member_chunk_ids: Vec<Uuid>,
}

impl ScoredChunk {
    pub fn new_text(
        chunk_id: Uuid,
        doc_id: Uuid,
        content: String,
        score: f32,
        source: String,
        page: Option<i64>,
    ) -> Self {
        Self {
            chunk_id,
            doc_id,
            content,
            score,
            source,
            page,
            chunk_type: "text".to_string(),
            asset_id: None,
            caption: None,
            image_path: None,
            parser_backend: None,
            source_locator: None,
            parse_run_id: None,
            cursor: None,
            member_chunk_ids: Vec::new(),
        }
    }

    /// Member ids for reseen closure; falls back to `[chunk_id]` when empty.
    pub fn members(&self) -> Vec<Uuid> {
        if self.member_chunk_ids.is_empty() {
            vec![self.chunk_id]
        } else {
            self.member_chunk_ids.clone()
        }
    }

    pub fn with_metadata(
        mut self,
        chunk_type: String,
        parser_backend: Option<String>,
        source_locator: Option<Value>,
    ) -> Self {
        self.chunk_type = chunk_type;
        self.parser_backend = parser_backend;
        if self.cursor.is_none() {
            self.cursor = cursor_from_value(source_locator.as_ref());
        }
        self.source_locator = source_locator;
        self
    }

    pub fn with_cursor(mut self, cursor: Option<i32>) -> Self {
        self.cursor = cursor;
        self
    }
}

/// Parse ingest cursor from `source_locator` or chunk metadata JSON.
pub fn cursor_from_value(v: Option<&Value>) -> Option<i32> {
    let obj = v?.as_object()?;
    obj.get("cursor")
        .and_then(|c| {
            c.as_i64()
                .or_else(|| c.as_u64().map(|u| u as i64))
                .or_else(|| c.as_str().and_then(|s| s.parse().ok()))
        })
        .map(|i| i as i32)
}

/// One recall list carrying its plan weight — input to weighted RRF merge
/// across rag-plan items.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeightedChunkList {
    pub weight: f32,
    pub chunks: Vec<ScoredChunk>,
}

#[derive(Debug, Clone)]
pub struct Bm25SearchRequest {
    pub auth: AuthContext,
    pub query: String,
    pub doc_ids: Option<Vec<Uuid>>,
    pub limit: usize,
}

#[derive(Debug, Clone)]
pub struct Bm25SearchTrace {
    pub backend: String,
    pub raw_hit_count: usize,
    pub hydrated_hit_count: usize,
    pub fallback_reason: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Bm25SearchOutput {
    pub chunks: Vec<ScoredChunk>,
    pub trace: Bm25SearchTrace,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentIndexBatch {
    pub owner_user_id: UserId,
    pub workspace_id: Option<Uuid>,
    pub document_id: Uuid,
    pub parse_run_id: Uuid,
    pub doc_version: u32,
    pub text_chunks: Vec<TextChunkIndexRecord>,
}

impl DocumentIndexBatch {
    /// Rebind owner / workspace for cloud import. Chunk ids stay put.
    pub fn rebind_owner(&mut self, owner_user_id: UserId, workspace_id: Uuid) {
        self.owner_user_id = owner_user_id;
        self.workspace_id = Some(workspace_id);
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextChunkIndexRecord {
    pub chunk_id: Uuid,
    pub content: String,
    pub page: Option<i64>,
    pub chunk_type: String,
    pub parser_backend: Option<String>,
    pub source_locator: Option<Value>,
    /// Character offset into the canonical document body (chunk text joined by
    /// `"\n\n"`). None for index-only records that are not body chunks
    /// (e.g. figure descriptions).
    #[serde(default)]
    pub body_offset: Option<i64>,
    /// Character length of the chunk within the canonical body.
    #[serde(default)]
    pub body_len: Option<i64>,
}

// ── Facet plane (Jev Wiki, ADR-0012) ────────────────────────────────────────

/// One raw `noul` judgment: `p` is the probability the label applies
/// (unthresholded).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FacetJudgment {
    pub axis: String,
    pub label: String,
    pub p: f32,
}

/// Facet rows for one judged chunk. `text_sha256` + body coordinates make the
/// chunk addressable across re-ingest so unchanged chunks reuse prior rows.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChunkFacetWrite {
    pub chunk_id: Uuid,
    pub body_offset: i64,
    pub body_len: i64,
    pub text_sha256: String,
    pub judgments: Vec<FacetJudgment>,
}

/// Full facet payload for one document parse run: chunk rows replace any prior
/// `chunk_facet` rows for the document and `doc_facet` is rebuilt as MAX(p).
#[derive(Debug, Clone)]
pub struct DocumentFacetBatch {
    pub owner_user_id: UserId,
    pub workspace_id: Option<Uuid>,
    pub document_id: Uuid,
    pub parse_run_id: Uuid,
    pub chunks: Vec<ChunkFacetWrite>,
}

/// Prior facet row eligible for reuse when a re-ingested chunk matches on
/// (body_offset, body_len, text_sha256).
#[derive(Debug, Clone)]
pub struct FacetReuseRow {
    pub body_offset: i64,
    pub body_len: i64,
    pub text_sha256: String,
    pub axis: String,
    pub label: String,
    pub p: f32,
}

// ── Facet read side (route/facet ops, ADR-0012 §3) ─────────────────────────

/// Posting-list row for the `facet` op: one chunk whose (axis, label)
/// judgment clears theta, ordered by p desc.
#[derive(Debug, Clone)]
pub struct FacetPosting {
    pub chunk_id: Uuid,
    pub doc_id: Uuid,
    pub p: f32,
    pub body_offset: Option<i64>,
    pub body_len: Option<i64>,
    /// Chunk head (first ~160 chars) for candidate display.
    pub head: Option<String>,
}

/// Raw facet row feeding route soft-match scoring: every fired (axis, label)
/// with p ≥ theta per candidate chunk, plus body coordinates.
#[derive(Debug, Clone)]
pub struct FacetChunkRow {
    pub chunk_id: Uuid,
    pub doc_id: Uuid,
    pub axis: String,
    pub label: String,
    pub p: f32,
    pub body_offset: Option<i64>,
    pub body_len: Option<i64>,
    pub head: Option<String>,
}

/// df(label) — chunks with p ≥ theta in scope; idf denominator for route
/// scoring. Numerator is `count_text_chunks` over the same scope.
#[derive(Debug, Clone)]
pub struct FacetLabelCount {
    pub axis: String,
    pub label: String,
    pub n: i64,
}

/// One body-covering chunk for canonical `read`: text occupying
/// `[body_offset, body_offset + body_len)` of the normalized markdown body.
#[derive(Debug, Clone)]
pub struct BodyWindowChunk {
    pub chunk_id: Uuid,
    pub body_offset: i64,
    pub body_len: i64,
    pub text: String,
    /// Format-provenance locator (page/bbox/…) for UI jump-back; auxiliary
    /// metadata, never the canonical locating semantic (spec §3.3).
    pub source_locator: Option<Value>,
}

/// Covering chunks for a body window plus the body's total character length.
#[derive(Debug, Clone, Default)]
pub struct BodyWindow {
    pub total_chars: i64,
    pub chunks: Vec<BodyWindowChunk>,
}

/// The chunk immediately following `chunk_id` in body order (E2E-149 q003:
/// a section heading ends one chunk and its list starts in the next, so the
/// continuation coordinates must travel with the hit).
#[derive(Debug, Clone)]
pub struct ChunkNeighbor {
    pub chunk_id: Uuid,
    pub doc_id: Uuid,
    pub body_offset: i64,
    pub body_len: i64,
    pub head: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IndexWriteReport {
    pub text_chunk_count: usize,
}

// ── Publish / export (ADR-0010 §5.6) ────────────────────────────────────────

/// Bundle format version for the publish part payload (manifest schema_version).
/// v2: retrieval index carries text chunks only — no vectors, entities,
/// relations, or graph passages (Jev-wiki runtime; ADR-0012).
/// v3: text chunk records carry canonical body coordinates (`body_offset`,
/// `body_len`); v2 bundles still deserialize (fields default to `None`).
pub const EXPORT_SCHEMA_VERSION: &str = "workspace_publish_bundle_v3";

/// Counts + identity for one document export (publish manifest slice).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DocumentExportManifest {
    pub schema_version: String,
    pub owner_user_id: UserId,
    pub workspace_id: Option<Uuid>,
    pub document_id: Uuid,
    pub parse_run_id: Uuid,
    pub doc_version: u32,
    pub text_chunk_count: usize,
}

/// Full export payload: manifest + index batch (text chunks only).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentIndexExport {
    pub manifest: DocumentExportManifest,
    pub batch: DocumentIndexBatch,
}

/// Request to export one document's retrieval index.
#[derive(Debug, Clone)]
pub struct ExportDocumentRequest {
    pub auth: AuthContext,
    pub document_id: Uuid,
    /// When set, only rows with this `workspace_id` are exported.
    pub workspace_id: Option<Uuid>,
}

/// Optional document-level meta for publish packaging (summary / TOC / profile).
/// Implementors may return empty until product document tables are wired.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DocumentExportMeta {
    pub summary: Option<String>,
    pub toc: Option<Value>,
    pub profile: Option<Value>,
}

/// Export port: read back index records for publish (ADR-0010 §5.6).
/// Separate from [`RetrievalReadPort`] (search path).
#[async_trait]
pub trait RetrievalExportPort: Send + Sync {
    /// Export one document's index rows.
    async fn export_document_index(
        &self,
        request: ExportDocumentRequest,
    ) -> anyhow::Result<DocumentIndexExport>;

    /// Optional document meta (summary/TOC/profile). Default: empty.
    async fn export_document_meta(
        &self,
        _auth: &AuthContext,
        _document_id: Uuid,
    ) -> anyhow::Result<DocumentExportMeta> {
        Ok(DocumentExportMeta::default())
    }

    /// List document ids that have at least one index row for the owner,
    /// optionally scoped to a workspace.
    async fn list_indexed_document_ids(
        &self,
        auth: &AuthContext,
        workspace_id: Option<Uuid>,
    ) -> anyhow::Result<Vec<Uuid>>;
}

/// Read/query contract for the retrieval data plane.
///
/// Consumers that only run queries (e.g. `RagRuntime` during a chat turn) depend
/// on this narrow trait instead of the full [`RetrievalDataPlane`], so they are
/// not coupled to write/schema methods they never call.
#[async_trait]
pub trait RetrievalReadPort: Send + Sync {
    async fn search_bm25(&self, request: Bm25SearchRequest) -> anyhow::Result<Bm25SearchOutput>;

    /// Count indexed text (body) chunks for the given doc scope.
    ///
    /// Used by the retrieval runtime to size the dynamic rough-recall budget
    /// (docscope chunk total × fraction). Returns 0 by default so stubs and
    /// adapters without a count capability fall back to the configured floor.
    async fn count_text_chunks(
        &self,
        _auth: &AuthContext,
        _doc_ids: &[Uuid],
    ) -> anyhow::Result<usize> {
        Ok(0)
    }

    /// List ALL text (body) chunks for the given doc scope with full content.
    ///
    /// Backs host `doc_scan` / sandbox `client.doc_scan`: code-side scan over
    /// traversal/aggregate operators (re, collections, set, ...) over a doc's
    /// entire chunk set — for "how many / count / distribution" queries that
    /// dense/lexical top-K cannot answer. Returns empty by default so stubs and
    /// adapters without a scan capability degrade gracefully.
    async fn list_text_chunks(
        &self,
        _auth: &AuthContext,
        _doc_ids: &[Uuid],
    ) -> anyhow::Result<Vec<ScoredChunk>> {
        Ok(Vec::new())
    }

    /// Posting list for the `facet` op: chunks whose (axis, label) judgment
    /// has p ≥ theta in scope, p-desc, capped at `limit`. `doc_ids` empty =
    /// empty result (scope is always an explicit doc set, like the siblings).
    async fn facet_postings(
        &self,
        _auth: &AuthContext,
        _axis: &str,
        _label: &str,
        _theta: f64,
        _doc_ids: &[Uuid],
        _limit: usize,
    ) -> anyhow::Result<Vec<FacetPosting>> {
        Ok(Vec::new())
    }

    /// Route scoring substrate: `chunk_facet` rows for the fired
    /// (axis, label) set with p ≥ theta in scope, joined to body coordinates.
    async fn facet_chunk_rows(
        &self,
        _auth: &AuthContext,
        _labels: &[(String, String)],
        _theta: f64,
        _doc_ids: &[Uuid],
    ) -> anyhow::Result<Vec<FacetChunkRow>> {
        Ok(Vec::new())
    }

    /// Safety probe: `chunk_facet` safety-axis rows with p ≥ theta for the
    /// given chunk ids — evidence intake suppresses chunks a payload
    /// verdict fired on. Chunk-id keyed (not scope-keyed): the caller holds
    /// the exact evidence set.
    async fn chunk_safety_probs(
        &self,
        _auth: &AuthContext,
        _chunk_ids: &[Uuid],
        _theta: f64,
    ) -> anyhow::Result<Vec<FacetChunkRow>> {
        Ok(Vec::new())
    }

    /// Per-label document frequency (chunk count with p ≥ theta) in scope —
    /// idf denominators for route soft-match scoring.
    async fn facet_label_counts(
        &self,
        _auth: &AuthContext,
        _theta: f64,
        _doc_ids: &[Uuid],
    ) -> anyhow::Result<Vec<FacetLabelCount>> {
        Ok(Vec::new())
    }

    /// Canonical-body window for `doc_read`: chunks covering
    /// `[offset, offset+len)` ordered by `body_offset`, plus total body length.
    async fn body_window(
        &self,
        _auth: &AuthContext,
        _doc_id: Uuid,
        _offset: i64,
        _len: i64,
    ) -> anyhow::Result<BodyWindow> {
        Ok(BodyWindow::default())
    }

    /// The chunk right after `chunk_id` in body order (default: none).
    async fn next_chunk(
        &self,
        _auth: &AuthContext,
        _chunk_id: Uuid,
    ) -> anyhow::Result<Option<ChunkNeighbor>> {
        Ok(None)
    }
}

/// Full data plane: extends [`RetrievalReadPort`] with **required** index
/// write/schema methods used by the ingestion worker and bootstrap.
///
/// Read-only consumers should depend on [`RetrievalReadPort`] only — do not
/// implement this trait with stub writes.
#[async_trait]
pub trait RetrievalDataPlane: RetrievalReadPort {
    async fn ensure_schema(&self) -> anyhow::Result<()>;

    async fn replace_document_index(
        &self,
        batch: DocumentIndexBatch,
    ) -> anyhow::Result<IndexWriteReport>;

    async fn delete_document_index(
        &self,
        auth: &AuthContext,
        document_id: Uuid,
    ) -> anyhow::Result<()>;

    /// Replace all facet rows for a document: delete prior `chunk_facet` rows,
    /// insert `batch.chunks`, rebuild `doc_facet` as MAX(p) per (axis, label).
    async fn replace_document_facets(
        &self,
        batch: DocumentFacetBatch,
    ) -> anyhow::Result<()>;

    /// Prior facet rows for a document, keyed by body coordinates + text hash,
    /// so a re-ingested chunk that did not change can reuse its judgments
    /// without another Jev call.
    async fn facet_reuse_candidates(
        &self,
        owner_user_id: UserId,
        document_id: Uuid,
    ) -> anyhow::Result<Vec<FacetReuseRow>>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use contracts::auth_runtime::SubjectKind;

    struct PartialRetrievalDataPlane;

    #[async_trait]
    impl RetrievalReadPort for PartialRetrievalDataPlane {
        async fn search_bm25(
            &self,
            _request: Bm25SearchRequest,
        ) -> anyhow::Result<Bm25SearchOutput> {
            Ok(Bm25SearchOutput {
                chunks: Vec::new(),
                trace: Bm25SearchTrace {
                    backend: "test".to_string(),
                    raw_hit_count: 0,
                    hydrated_hit_count: 0,
                    fallback_reason: None,
                },
            })
        }
    }

    #[async_trait]
    impl RetrievalDataPlane for PartialRetrievalDataPlane {
        async fn ensure_schema(&self) -> anyhow::Result<()> {
            Ok(())
        }

        async fn replace_document_index(
            &self,
            _batch: DocumentIndexBatch,
        ) -> anyhow::Result<IndexWriteReport> {
            Ok(IndexWriteReport {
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
            _batch: DocumentFacetBatch,
        ) -> anyhow::Result<()> {
            Ok(())
        }

        async fn facet_reuse_candidates(
            &self,
            _owner_user_id: UserId,
            _document_id: Uuid,
        ) -> anyhow::Result<Vec<FacetReuseRow>> {
            Ok(Vec::new())
        }
    }

    fn auth_context() -> AuthContext {
        AuthContext::new(UserId::from(Uuid::from_u128(1)), SubjectKind::System)
    }

    #[tokio::test]
    async fn write_methods_are_required_on_full_data_plane() {
        let data_plane = PartialRetrievalDataPlane;
        let auth = auth_context();
        data_plane.ensure_schema().await.unwrap();
        data_plane
            .delete_document_index(&auth, Uuid::from_u128(2))
            .await
            .unwrap();
    }

    #[test]
    fn rebind_owner_retargets_batch() {
        let mut batch = DocumentIndexBatch {
            owner_user_id: UserId::from(Uuid::from_u128(1)),
            workspace_id: None,
            document_id: Uuid::from_u128(2),
            parse_run_id: Uuid::from_u128(3),
            doc_version: 1,
            text_chunks: vec![TextChunkIndexRecord {
                chunk_id: Uuid::from_u128(4),
                content: "c".into(),
                page: None,
                chunk_type: "text".into(),
                parser_backend: None,
                source_locator: None,
                body_offset: Some(0),
                body_len: Some(1),
            }],
        };
        let new_owner = UserId::from(Uuid::from_u128(99));
        let new_ws = Uuid::from_u128(77);
        batch.rebind_owner(new_owner, new_ws);
        assert_eq!(batch.owner_user_id, new_owner);
        assert_eq!(batch.workspace_id, Some(new_ws));
        assert_eq!(batch.document_id, Uuid::from_u128(2));
        assert_eq!(batch.text_chunks[0].chunk_id, Uuid::from_u128(4));
    }

    #[test]
    fn export_manifest_roundtrip() {
        let manifest = DocumentExportManifest {
            schema_version: EXPORT_SCHEMA_VERSION.to_string(),
            owner_user_id: UserId::from(Uuid::from_u128(1)),
            workspace_id: Some(Uuid::from_u128(2)),
            document_id: Uuid::from_u128(3),
            parse_run_id: Uuid::from_u128(4),
            doc_version: 7,
            text_chunk_count: 1,
        };
        let encoded = serde_json::to_value(&manifest).unwrap();
        let decoded: DocumentExportManifest = serde_json::from_value(encoded).unwrap();
        assert_eq!(decoded, manifest);
        assert_eq!(decoded.schema_version, EXPORT_SCHEMA_VERSION);
    }
}
