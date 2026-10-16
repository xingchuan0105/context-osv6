//! ADR-0015 local-source freshness: domain-level tests on memory adapters with
//! real temp files. Covers bind → clean / dirty / touch-only / missing /
//! flag-off / racy-clean verdicts.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use app_billing::BillingContext;
use app_core::{
    AnalyticsServiceCtx, DocumentStorePort, MemoryBillingQuotaPort,
    MemoryDocumentStore, MemoryState, MemoryStateHandles, ObjectStoreConfig, StorageContext,
    StorageContextParts, StorageInfra, StorageStores,
};
use async_trait::async_trait;
use common::{AppError, CreateWorkspaceRequest};
use contracts::auth_runtime::{ActorId, AuthContext, SubjectKind, UserId};
use contracts::documents::DocumentStatus;
use tokio::sync::RwLock;
use uuid::Uuid;

use app_documents::DocumentContext;

struct TestObjectStore;

#[async_trait]
impl app_core::ObjectStorePort for TestObjectStore {
    async fn put(&self, _path: &str, _bytes: &[u8]) -> Result<(), AppError> {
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
        Err(app_core::ObjectStoreHeadError::NotFound {
            path: String::new(),
        })
    }

    async fn presigned_get_url(&self, _path: &str, _ttl_secs: u64) -> Result<String, AppError> {
        Ok(String::new())
    }
}

fn test_auth() -> AuthContext {
    AuthContext::new(UserId::from(Uuid::nil()), SubjectKind::User)
        .with_actor_id(ActorId::new(Uuid::nil()))
        .with_request_id("local-sources-test")
}

fn memory_storage() -> (StorageContext, Arc<RwLock<MemoryState>>) {
    let memory_state = Arc::new(RwLock::new(MemoryState::default()));
    let storage = StorageContext::from_parts(StorageContextParts {
        infra: StorageInfra {
            postgres_health: None,
            postgres_configured: false,
            uses_memory_adapters: StorageInfra::memory_adapters_flag(true),
            max_upload_file_size_bytes: 10 * 1024 * 1024,
        },
        stores: StorageStores {
            document_store: Some(Arc::new(MemoryDocumentStore::new(memory_state.clone()))),
            auth_store: None,
            admin_store: None,
            billing_quota: Some(Arc::new(MemoryBillingQuotaPort)),
            billing_store: None,
            share_store: None,
            chat_persistence: None,
        },
        memory: MemoryStateHandles {
            inner: memory_state.clone(),
            api_keys: Arc::new(RwLock::new(BTreeMap::new())),
            api_key_hashes: Arc::new(RwLock::new(BTreeMap::new())),
        },
        objects: ObjectStoreConfig {
            object_store: Arc::new(TestObjectStore),
            public_base_url: "http://localhost".to_string(),
            object_root: "/tmp/avrag-local-sources-test".to_string(),
            upload_expire_sec: 3600,
            download_expire_sec: 3600,
        },
    });
    (storage, memory_state)
}

fn write_file(dir: &Path, name: &str, body: &[u8]) -> PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, body).expect("write temp file");
    path
}

fn fingerprint_of(path: &Path) -> (i64, i64, String) {
    let metadata = std::fs::metadata(path).expect("stat temp file");
    let mtime_ns = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(SystemTime::UNIX_EPOCH).ok())
        .map(|duration| duration.as_nanos() as i64)
        .unwrap_or_default();
    let bytes = std::fs::read(path).expect("read temp file");
    use sha2::Digest;
    (
        mtime_ns,
        metadata.len() as i64,
        format!("{:x}", sha2::Sha256::digest(&bytes)),
    )
}

async fn bound_fixture(
    ctx: &DocumentContext,
    storage: &StorageContext,
    auth: &AuthContext,
    billing: &BillingContext,
    analytics: &AnalyticsServiceCtx,
    path: &Path,
) -> (String, String) {
    let workspace = ctx
        .create_workspace(
            auth,
            storage,
            analytics,
            CreateWorkspaceRequest {
                name: "Local KB".to_string(),
                description: String::new(),
            },
        )
        .await
        .expect("create workspace");
    let added = ctx
        .add_local_source(
            auth,
            storage,
            billing,
            analytics,
            &workspace.id,
            path.to_str().unwrap(),
        )
        .await
        .expect("add local source");
    (workspace.id, added.document_id)
}

#[tokio::test]
async fn add_local_source_binds_file_and_first_scan_is_clean() {
    let dir = std::env::temp_dir().join(format!("ls-clean-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = write_file(&dir, "note.md", b"hello local world");

    let ctx = DocumentContext::new().with_local_sources_enabled(true);
    let (storage, memory) = memory_storage();
    let auth = test_auth();
    let billing = BillingContext::new(None, "shadow".to_string());
    let analytics = AnalyticsServiceCtx::new(None);

    let (workspace_id, _document_id) =
        bound_fixture(&ctx, &storage, &auth, &billing, &analytics, &file).await;

    {
        let state = memory.read().await;
        assert_eq!(state.local_sources.len(), 1, "binding row exists");
    }

    let report = ctx
        .reconcile_local_sources(&auth, &storage, &billing, &workspace_id)
        .await;
    assert_eq!(report.bound, 1);
    assert!(
        report.clean + report.refingerprinted == 1,
        "untouched file is clean or racy-confirmed: {report:?}"
    );
    assert_eq!(report.recompiled, 0);
    assert_eq!(report.deleted, 0);
}

#[tokio::test]
async fn reconcile_recompiles_dirty_document() {
    let dir = std::env::temp_dir().join(format!("ls-dirty-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = write_file(&dir, "note.md", b"version one");

    let ctx = DocumentContext::new().with_local_sources_enabled(true);
    let (storage, memory) = memory_storage();
    let auth = test_auth();
    let billing = BillingContext::new(None, "shadow".to_string());
    let analytics = AnalyticsServiceCtx::new(None);
    let (workspace_id, document_id) =
        bound_fixture(&ctx, &storage, &auth, &billing, &analytics, &file).await;

    // Edit with different-length content so (mtime,size) visibly drifts.
    std::fs::write(&file, b"version two, a longer revision").unwrap();

    let report = ctx
        .reconcile_local_sources(&auth, &storage, &billing, &workspace_id)
        .await;
    assert_eq!(report.recompiled, 1, "dirty doc queued for recompile");
    assert_eq!(report.deleted, 0);

    let state = memory.read().await;
    let stored = state.documents.get(&document_id).expect("document exists");
    assert_eq!(
        stored.document.status,
        DocumentStatus::Queued,
        "drifted document evicted from the retrieval surface"
    );
    // First drift enqueue inserts → observed fingerprint persisted.
    let binding = state.local_sources.get(&document_id).expect("binding kept");
    let (new_mtime, new_size, new_sha) = fingerprint_of(&file);
    assert_eq!(
        (binding.mtime_ns, binding.size_bytes, binding.sha256_hex.as_deref()),
        (new_mtime, new_size, Some(new_sha.as_str())),
        "accepted enqueue persists the observed fingerprint"
    );
}

/// A pre-occupied idempotency key (in-flight task) absorbs the enqueue; the
/// stale fingerprint is left in place so the next scan re-detects the drift.
#[tokio::test]
async fn reconcile_deduped_enqueue_keeps_fingerprint_stale() {
    let dir = std::env::temp_dir().join(format!("ls-dedup-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = write_file(&dir, "note.md", b"version one");

    let ctx = DocumentContext::new().with_local_sources_enabled(true);
    let (storage, memory) = memory_storage();
    let auth = test_auth();
    let billing = BillingContext::new(None, "shadow".to_string());
    let analytics = AnalyticsServiceCtx::new(None);
    let (workspace_id, document_id) =
        bound_fixture(&ctx, &storage, &auth, &billing, &analytics, &file).await;

    std::fs::write(&file, b"version two, a longer revision").unwrap();
    let (new_mtime, _new_size, new_sha) = fingerprint_of(&file);
    let revision = u32::from_str_radix(&new_sha[..8], 16).unwrap() ^ (new_mtime as u32);
    let owner = memory
        .read()
        .await
        .local_sources
        .get(&document_id)
        .unwrap()
        .owner_user_id
        .clone();
    memory.write().await.ingestion_task_keys.insert(format!(
        "{owner}:{document_id}:reindex:{revision}"
    ));

    let report = ctx
        .reconcile_local_sources(&auth, &storage, &billing, &workspace_id)
        .await;
    assert_eq!(report.recompiled, 1, "deduped drift still reports recompile");

    let state = memory.read().await;
    let binding = state.local_sources.get(&document_id).expect("binding kept");
    assert_ne!(
        binding.sha256_hex.as_deref(),
        Some(new_sha.as_str()),
        "deduped enqueue keeps the stale fingerprint for the next scan"
    );
}

#[tokio::test]
async fn reconcile_tombstones_missing_file() {
    let dir = std::env::temp_dir().join(format!("ls-gone-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = write_file(&dir, "note.md", b"about to vanish");

    let ctx = DocumentContext::new().with_local_sources_enabled(true);
    let (storage, memory) = memory_storage();
    let auth = test_auth();
    let billing = BillingContext::new(None, "shadow".to_string());
    let analytics = AnalyticsServiceCtx::new(None);
    let (workspace_id, document_id) =
        bound_fixture(&ctx, &storage, &auth, &billing, &analytics, &file).await;

    std::fs::remove_file(&file).unwrap();

    let report = ctx
        .reconcile_local_sources(&auth, &storage, &billing, &workspace_id)
        .await;
    assert_eq!(report.deleted, 1);

    let state = memory.read().await;
    assert!(
        state.local_sources.get(&document_id).is_none(),
        "binding dropped with the tombstone"
    );
    let stored = state.documents.get(&document_id).expect("row kept");
    assert!(
        matches!(
            stored.document.status,
            DocumentStatus::Deleting | DocumentStatus::Deleted
        ),
        "missing file tombstones the document"
    );
}

#[tokio::test]
async fn reconcile_touch_only_refingerprints_without_recompile() {
    let dir = std::env::temp_dir().join(format!("ls-touch-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = write_file(&dir, "note.md", b"same bytes, newer clock");

    let ctx = DocumentContext::new().with_local_sources_enabled(true);
    let (storage, _memory) = memory_storage();
    let auth = test_auth();
    let billing = BillingContext::new(None, "shadow".to_string());
    let analytics = AnalyticsServiceCtx::new(None);
    let (workspace_id, _document_id) =
        bound_fixture(&ctx, &storage, &auth, &billing, &analytics, &file).await;

    // Same content, fresh mtime — the sha check must veto a needless recompile.
    std::fs::File::options()
        .write(true)
        .open(&file)
        .unwrap()
        .set_modified(SystemTime::now() + std::time::Duration::from_secs(2))
        .unwrap();

    let report = ctx
        .reconcile_local_sources(&auth, &storage, &billing, &workspace_id)
        .await;
    assert_eq!(report.refingerprinted, 1, "sha-confirmed touch");
    assert_eq!(report.recompiled, 0);
}

#[tokio::test]
async fn flag_off_disables_bind_and_reconcile() {
    let dir = std::env::temp_dir().join(format!("ls-off-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = write_file(&dir, "note.md", b"cloud must not read this");

    let ctx = DocumentContext::new();
    let (storage, _memory) = memory_storage();
    let auth = test_auth();
    let billing = BillingContext::new(None, "shadow".to_string());
    let analytics = AnalyticsServiceCtx::new(None);

    let workspace = ctx
        .create_workspace(
            &auth,
            &storage,
            &analytics,
            CreateWorkspaceRequest {
                name: "Local KB".to_string(),
                description: String::new(),
            },
        )
        .await
        .unwrap();

    let error = ctx
        .add_local_source(
            &auth,
            &storage,
            &billing,
            &analytics,
            &workspace.id,
            file.to_str().unwrap(),
        )
        .await
        .expect_err("disabled gate rejects path ingest");
    assert_eq!(error.code(), "local_sources_disabled");

    let report = ctx
        .reconcile_local_sources(&auth, &storage, &billing, &workspace.id)
        .await;
    assert_eq!(report.bound, 0);
}

#[tokio::test]
async fn racy_clean_file_earns_one_sha_recheck() {
    let dir = std::env::temp_dir().join(format!("ls-racy-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = write_file(&dir, "note.md", b"same-tick rewrite candidate");

    let ctx = DocumentContext::new().with_local_sources_enabled(true);
    let (storage, memory) = memory_storage();
    let auth = test_auth();
    let billing = BillingContext::new(None, "shadow".to_string());
    let analytics = AnalyticsServiceCtx::new(None);
    let (workspace_id, document_id) =
        bound_fixture(&ctx, &storage, &auth, &billing, &analytics, &file).await;

    // Forge the racily-clean state: stored fingerprint matches the file but
    // last_scan predates the file mtime → stat can't be trusted → sha recheck.
    let (mtime_ns, size_bytes, sha) = fingerprint_of(&file);
    let store: Arc<dyn DocumentStorePort> = Arc::new(MemoryDocumentStore::new(memory.clone()));
    store
        .update_local_source_fingerprint(
            &auth,
            Uuid::parse_str(&document_id).unwrap(),
            mtime_ns,
            size_bytes,
            Some(&sha),
            mtime_ns - 1,
        )
        .await
        .unwrap();

    let report = ctx
        .reconcile_local_sources(&auth, &storage, &billing, &workspace_id)
        .await;
    assert_eq!(report.refingerprinted, 1, "racy file sha-confirmed clean");
    assert_eq!(report.recompiled, 0);

    let state = memory.read().await;
    let binding = state.local_sources.get(&document_id).unwrap();
    assert!(
        binding.last_scan_ns > mtime_ns - 1,
        "scan stamp advanced past the racy window"
    );
}

// -- ADR-0015 §9: directory mounts ---------------------------------------------

async fn dir_fixture(
    ctx: &DocumentContext,
    storage: &StorageContext,
    auth: &AuthContext,
    billing: &BillingContext,
    analytics: &AnalyticsServiceCtx,
    dir: &Path,
) -> String {
    let workspace = ctx
        .create_workspace(
            auth,
            storage,
            analytics,
            CreateWorkspaceRequest {
                name: "Local KB".to_string(),
                description: String::new(),
            },
        )
        .await
        .expect("create workspace");
    ctx.add_local_dir(auth, storage, billing, &workspace.id, dir.to_str().unwrap())
        .await
        .expect("add local dir");
    workspace.id
}

#[tokio::test]
async fn add_local_dir_registers_supported_files() {
    let root = std::env::temp_dir().join(format!("ld-reg-{}", Uuid::new_v4()));
    let nested = root.join("papers");
    std::fs::create_dir_all(&nested).unwrap();
    write_file(&root, "a.md", b"alpha");
    write_file(&nested, "b.txt", b"beta nested");
    write_file(&root, "skip.exe", b"MZ not a document");

    let ctx = DocumentContext::new().with_local_sources_enabled(true);
    let (storage, memory) = memory_storage();
    let auth = test_auth();
    let billing = BillingContext::new(None, "shadow".to_string());
    let analytics = AnalyticsServiceCtx::new(None);

    let workspace_id = dir_fixture(&ctx, &storage, &auth, &billing, &analytics, &root).await;

    let state = memory.read().await;
    let canonical = std::fs::canonicalize(&root).unwrap().to_string_lossy().to_string();
    assert!(
        state
            .local_dirs
            .values()
            .any(|dir| dir.path == canonical && dir.workspace_id == workspace_id),
        "dir mount row persisted"
    );
    let bound: Vec<_> = state
        .local_sources
        .values()
        .filter(|binding| binding.dir_path.as_deref() == Some(canonical.as_str()))
        .collect();
    assert_eq!(bound.len(), 2, "only supported files become bound docs");
    assert!(
        bound.iter().all(|binding| !binding.path.ends_with("skip.exe")),
        "unsupported extension skipped"
    );
}

#[tokio::test]
async fn reconcile_dir_diff_adds_and_removes() {
    let root = std::env::temp_dir().join(format!("ld-diff-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&root).unwrap();
    let stale = write_file(&root, "stale.md", b"will be deleted");

    let ctx = DocumentContext::new().with_local_sources_enabled(true);
    let (storage, memory) = memory_storage();
    let auth = test_auth();
    let billing = BillingContext::new(None, "shadow".to_string());
    let analytics = AnalyticsServiceCtx::new(None);
    let workspace_id = dir_fixture(&ctx, &storage, &auth, &billing, &analytics, &root).await;

    // Disk moves on: one file deleted, one file dropped in.
    std::fs::remove_file(&stale).unwrap();
    write_file(&root, "fresh.md", b"dropped after mount");

    let report = ctx
        .reconcile_local_sources(&auth, &storage, &billing, &workspace_id)
        .await;
    assert_eq!(report.deleted, 1, "vanished file tombstoned via dir diff");
    assert_eq!(report.added, 1, "new file registered via dir diff");

    let state = memory.read().await;
    let canonical = std::fs::canonicalize(&root).unwrap().to_string_lossy().to_string();
    let paths: Vec<String> = state
        .local_sources
        .values()
        .filter(|binding| binding.dir_path.as_deref() == Some(canonical.as_str()))
        .map(|binding| binding.path.clone())
        .collect();
    assert_eq!(paths.len(), 1);
    assert!(paths[0].ends_with("fresh.md"), "only the live file is bound");
}

#[tokio::test]
async fn unreadable_dir_mount_skips_subtree_without_tombstoning() {
    let root = std::env::temp_dir().join(format!("ld-gone-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&root).unwrap();
    write_file(&root, "kept.md", b"drive content");

    let ctx = DocumentContext::new().with_local_sources_enabled(true);
    let (storage, memory) = memory_storage();
    let auth = test_auth();
    let billing = BillingContext::new(None, "shadow".to_string());
    let analytics = AnalyticsServiceCtx::new(None);
    let workspace_id = dir_fixture(&ctx, &storage, &auth, &billing, &analytics, &root).await;

    // Mount point vanishes wholesale (detached drive) — environmental, not a
    // deletion signal: the subtree is skipped, documents stay retrievable.
    std::fs::remove_dir_all(&root).unwrap();

    let report = ctx
        .reconcile_local_sources(&auth, &storage, &billing, &workspace_id)
        .await;
    assert_eq!(report.deleted, 0, "unreadable mount must not mass-tombstone");
    assert_eq!(report.failed, 1);

    let state = memory.read().await;
    assert_eq!(
        state.local_sources.len(),
        1,
        "binding survives the detached-mount scan"
    );
}

#[tokio::test]
async fn re_adding_bound_path_is_idempotent() {
    let dir = std::env::temp_dir().join(format!("ld-dup-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = write_file(&dir, "dup.md", b"one file one document");

    let ctx = DocumentContext::new().with_local_sources_enabled(true);
    let (storage, memory) = memory_storage();
    let auth = test_auth();
    let billing = BillingContext::new(None, "shadow".to_string());
    let analytics = AnalyticsServiceCtx::new(None);
    let (workspace_id, document_id) =
        bound_fixture(&ctx, &storage, &auth, &billing, &analytics, &file).await;

    let again = ctx
        .add_local_source(
            &auth,
            &storage,
            &billing,
            &analytics,
            &workspace_id,
            file.to_str().unwrap(),
        )
        .await
        .expect("re-add is idempotent");
    assert_eq!(again.document_id, document_id);
    assert_eq!(again.status, "bound");

    let state = memory.read().await;
    assert_eq!(state.local_sources.len(), 1, "no duplicate binding/doc");
}
