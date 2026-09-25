//! ADR-0012 §4 stage-document node: the service persists the analysis as an
//! ordinary workspace document (origin=dag_stage), writes its body to object
//! storage, and queues the standard ingest task — the same pipeline uploads
//! take, so the staged doc re-enters the retrieval surface.

use std::sync::{Arc, Mutex};

use app_core::{DocumentStorePort, MemoryDocumentStore, MemoryState};
use app_documents::DocumentContext;
use common::AppError;
use contracts::auth_runtime::{AuthContext, SubjectKind, UserId};
use contracts::documents::DocumentStatus;
use tokio::sync::RwLock;
use uuid::Uuid;

#[derive(Default)]
struct RecordingObjectStore {
    puts: Mutex<Vec<(String, Vec<u8>)>>,
}

#[async_trait::async_trait]
impl app_core::ObjectStorePort for RecordingObjectStore {
    async fn put(&self, path: &str, bytes: &[u8]) -> Result<(), AppError> {
        self.puts
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push((path.to_string(), bytes.to_vec()));
        Ok(())
    }

    async fn put_stream(
        &self,
        _path: &str,
        _stream: app_core::ObjectStoreUploadStream,
    ) -> Result<(), AppError> {
        Ok(())
    }

    async fn get(&self, _path: &str) -> Result<Vec<u8>, AppError> {
        Ok(Vec::new())
    }

    async fn head(
        &self,
        _path: &str,
    ) -> Result<app_core::ObjectStoreMetadata, app_core::ObjectStoreHeadError> {
        Ok(app_core::ObjectStoreMetadata {
            size_bytes: 0,
            sha256_hex: None,
            content_type: None,
            etag: None,
        })
    }

    async fn presigned_get_url(&self, _path: &str, _ttl_secs: u64) -> Result<String, AppError> {
        Ok(String::new())
    }
}

fn memory_parts() -> (Arc<MemoryDocumentStore>, Arc<RecordingObjectStore>, AuthContext) {
    let memory_state = Arc::new(RwLock::new(MemoryState::default()));
    let store = Arc::new(MemoryDocumentStore::new(memory_state));
    let objects = Arc::new(RecordingObjectStore::default());
    let auth = AuthContext::new(
        UserId::from(Uuid::parse_str("00000000-0000-0000-0000-000000000001").unwrap()),
        SubjectKind::User,
    );
    (store, objects, auth)
}

#[tokio::test]
async fn stage_document_marks_origin_and_queues_ingest() {
    let (store, objects, auth) = memory_parts();
    let documents = DocumentContext::new();
    let workspace_id = Uuid::new_v4();
    let store_dyn: Arc<dyn app_core::DocumentStorePort> = store.clone();
    let objects_dyn: Arc<dyn app_core::ObjectStorePort> = objects.clone();

    let document = documents
        .stage_document(
            &auth,
            &store_dyn,
            &objects_dyn,
            workspace_id,
            "R1 归纳：竞争格局",
            "# 发现\n段落正文超过二十个字符的分析稿。",
        )
        .await
        .expect("stage_document");

    assert_eq!(document.origin, "dag_stage");
    assert!(document.file_name.ends_with(".md"), "{}", document.file_name);
    assert_eq!(document.mime_type, "text/markdown");
    assert_eq!(
        document.workspace_id.as_deref(),
        Some(workspace_id.to_string().as_str())
    );
    // Body reached object storage; ingest task was queued through the same
    // finalize path uploads take (row status flipped to queued).
    let puts = objects.puts.lock().unwrap();
    assert_eq!(puts.len(), 1);
    assert!(String::from_utf8_lossy(&puts[0].1).contains("分析稿"));
    drop(puts);
    // Workspace binding row exists (scope truth = binding table) and the
    // stored row is queued for ingestion.
    let bound = store
        .list_documents(&auth, Some(workspace_id), None)
        .await
        .expect("list");
    assert_eq!(bound.len(), 1);
    assert_eq!(bound[0].id, document.id);
    assert_eq!(bound[0].status, DocumentStatus::Queued);
    assert_eq!(bound[0].origin, "dag_stage");
}

#[tokio::test]
async fn stage_document_rejects_empty_title_and_body() {
    let (store, objects, auth) = memory_parts();
    let documents = DocumentContext::new();
    let store_dyn: Arc<dyn app_core::DocumentStorePort> = store;
    let objects_dyn: Arc<dyn app_core::ObjectStorePort> = objects;
    let workspace_id = Uuid::new_v4();

    let err = documents
        .stage_document(&auth, &store_dyn, &objects_dyn, workspace_id, "  ", "x")
        .await
        .unwrap_err();
    assert!(err.to_string().contains("title"), "{err}");
    let err = documents
        .stage_document(&auth, &store_dyn, &objects_dyn, workspace_id, "t", "  ")
        .await
        .unwrap_err();
    assert!(err.to_string().contains("body"), "{err}");
}
