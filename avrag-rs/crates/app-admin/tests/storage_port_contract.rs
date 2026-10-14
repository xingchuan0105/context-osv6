use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use app_admin::AdminContext;
use app_core::{
    AdminStorePort, MemoryAdminStore, MemoryState, MemoryStateHandles, ObjectStoreConfig,
    ObjectStorePort, StorageContext, StorageContextParts, StorageInfra, StorageStores,
    domain_rows::UserProfileRow,
};
use async_trait::async_trait;
use contracts::auth_runtime::{ActorId, AuthContext, UserId, SubjectKind};
use common::{ApiKeyRow, AppError, CreateApiKeyRequest, NotificationRow};
use contracts::UserPreferences;
use tokio::sync::RwLock;
use uuid::Uuid;

struct TestObjectStore;

#[async_trait]
impl ObjectStorePort for TestObjectStore {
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

#[test]
fn admin_modules_do_not_call_storage_pg_escape_hatch() {
    let forbidden = concat!("storage.", "pg(");
    let sources = [
        include_str!("../src/admin_context.rs"),
        include_str!("../src/preferences.rs"),
    ];
    for source in sources {
        assert!(
            !source.contains(forbidden),
            "app-admin must use typed storage ports, not the pg escape hatch"
        );
    }
}

#[derive(Clone, Default)]
struct RecordingAdminStore {
    preference_reads: Arc<std::sync::atomic::AtomicUsize>,
}

#[async_trait]
impl AdminStorePort for RecordingAdminStore {
    async fn get_user_profile(
        &self,
        _auth: &AuthContext,
        _user_id: Uuid,
    ) -> Result<Option<app_core::UserProfileRow>, AppError> {
        self.preference_reads
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(None)
    }

    async fn upsert_user_profile(
        &self,
        _auth: &AuthContext,
        _profile: &app_core::UserProfileRow,
    ) -> Result<(), AppError> {
        Ok(())
    }

    async fn list_api_keys(
        &self,
        _auth: &AuthContext,
        _workspace_id: Option<Uuid>,
    ) -> Result<Vec<ApiKeyRow>, AppError> {
        Ok(Vec::new())
    }

    async fn create_api_key(
        &self,
        _auth: &AuthContext,
        _workspace_id: Option<Uuid>,
        _name: &str,
        _permissions: &[String],
        _rate_limit_rpm: i32,
        _expires_at: Option<chrono::DateTime<chrono::Utc>>,
    ) -> Result<common::CreateApiKeyResponse, AppError> {
        Err(AppError::internal("not implemented"))
    }

    async fn revoke_api_key(
        &self,
        _auth: &AuthContext,
        _workspace_id: Option<Uuid>,
        _key_id: Uuid,
    ) -> Result<bool, AppError> {
        Ok(false)
    }

    async fn list_notifications(
        &self,
        _auth: &AuthContext,
        _user_id: Uuid,
        _limit: usize,
        _offset: usize,
    ) -> Result<Vec<NotificationRow>, AppError> {
        Ok(Vec::new())
    }

    async fn mark_notification_read(
        &self,
        _auth: &AuthContext,
        _user_id: Uuid,
        _notification_id: Uuid,
    ) -> Result<bool, AppError> {
        Ok(false)
    }

    async fn mark_all_notifications_read(
        &self,
        _auth: &AuthContext,
        _user_id: Uuid,
    ) -> Result<usize, AppError> {
        Ok(0)
    }

    async fn broadcast_notification(
        &self,
        _auth: &AuthContext,
        _event_type: &str,
        _title: &str,
        _body: &str,
        _data: serde_json::Value,
    ) -> Result<usize, AppError> {
        Ok(0)
    }


    async fn submit_feedback(
        &self,
        _auth: &AuthContext,
        _user_id: Uuid,
        kind: &str,
        message: &str,
        _page_url: &str,
        _locale: &str,
        _app_version: &str,
    ) -> Result<common::FeedbackRow, AppError> {
        Ok(common::FeedbackRow {
            id: "fb-test".to_string(),
            owner_user_id: String::new(),
            user_id: String::new(),
            kind: kind.to_string(),
            message: message.to_string(),
            page_url: String::new(),
            locale: String::new(),
            app_version: String::new(),
            created_at: String::new(),
        })
    }

    async fn list_feedback(
        &self,
        _auth: &AuthContext,
        _limit: usize,
        _offset: usize,
    ) -> Result<Vec<common::FeedbackRow>, AppError> {
        Ok(vec![])
    }

    async fn ensure_admin_access(&self, _auth: &AuthContext) -> Result<(), AppError> {
        Ok(())
    }

    async fn billing_overview(
        &self,
        _auth: &AuthContext,
    ) -> Result<app_core::AdminBillingOverview, AppError> {
        Ok(app_core::AdminBillingOverview {
            active_subscriptions: 0,
            past_due_subscriptions: 0,
            unpaid_subscriptions: 0,
            canceled_subscriptions: 0,
        })
    }

    async fn rag_health(
        &self,
        _auth: &AuthContext,
    ) -> Result<app_core::AdminRagHealthStatus, AppError> {
        Ok(app_core::AdminRagHealthStatus {
            failed_documents: 0,
            queued_tasks: 0,
            processing_tasks: 0,
            dead_letter_tasks: 0,
            recent_guard_events: 0,
        })
    }

    async fn worker_status(
        &self,
        _auth: &AuthContext,
    ) -> Result<app_core::AdminWorkerStatus, AppError> {
        Ok(app_core::AdminWorkerStatus {
            runtime_mode: "memory",
            queued_tasks: 0,
            processing_tasks: 0,
            dead_letter_tasks: 0,
            failed_documents: 0,
        })
    }

    async fn degradation_status(
        &self,
        _auth: &AuthContext,
    ) -> Result<app_core::AdminDegradationStatus, AppError> {
        Ok(app_core::AdminDegradationStatus {
            failed_documents: 0,
            recent_guard_events: 0,
            share_access_events: 0,
        })
    }

    async fn list_feature_flags(
        &self,
        _auth: &AuthContext,
    ) -> Result<Vec<app_core::AdminFeatureFlagEntry>, AppError> {
        Ok(Vec::new())
    }

    async fn list_feature_flag_change_requests(
        &self,
        _auth: &AuthContext,
        _status: Option<&str>,
    ) -> Result<Vec<app_core::AdminFeatureFlagChangeRequest>, AppError> {
        Ok(Vec::new())
    }

    async fn create_feature_flag_change_request(
        &self,
        _auth: &AuthContext,
        _key: &str,
        _enabled: bool,
        _reason: &str,
    ) -> Result<app_core::AdminFeatureFlagChangeRequest, AppError> {
        Err(AppError::internal("not implemented"))
    }

    async fn review_feature_flag_change_request(
        &self,
        _auth: &AuthContext,
        _request_id: &str,
        _approved: bool,
        _review_note: Option<&str>,
    ) -> Result<app_core::AdminFeatureFlagChangeRequest, AppError> {
        Err(AppError::internal("not implemented"))
    }

    async fn list_accounts(
        &self,
        _auth: &AuthContext,
        _page: usize,
        _per_page: usize,
    ) -> Result<Vec<app_core::AdminAccountInfo>, AppError> {
        Ok(Vec::new())
    }

    async fn get_account(
        &self,
        _auth: &AuthContext,
        _org_id: UserId,
    ) -> Result<app_core::AdminAccountInfo, AppError> {
        Err(AppError::not_found(
            "org_not_found",
            "Organization not found",
        ))
    }

    async fn list_users(
        &self,
        _auth: &AuthContext,
        _org_id: UserId,
    ) -> Result<Vec<app_core::AdminUserInfo>, AppError> {
        Ok(Vec::new())
    }

    async fn delete_user(
        &self,
        _auth: &AuthContext,
        _org_id: UserId,
        _user_id: Uuid,
    ) -> Result<(), AppError> {
        Ok(())
    }

    async fn get_usage(
        &self,
        _auth: &AuthContext,
        _org_id: UserId,
        _period: &str,
    ) -> Result<app_core::AdminUsageStats, AppError> {
        Err(AppError::not_found(
            "org_not_found",
            "Organization not found",
        ))
    }

    async fn set_account_blocked(
        &self,
        _auth: &AuthContext,
        _org_id: UserId,
        _blocked: bool,
    ) -> Result<(), AppError> {
        Ok(())
    }

    async fn list_audit_logs(
        &self,
        _auth: &AuthContext,
        _query: &app_core::AdminAuditLogQuery,
    ) -> Result<app_core::AdminAuditLogPage, AppError> {
        Ok(app_core::AdminAuditLogPage {
            items: Vec::new(),
            total: 0,
            page: 1,
            per_page: 50,
        })
    }

    async fn export_audit_logs_csv(
        &self,
        _auth: &AuthContext,
        _query: &app_core::AdminAuditLogQuery,
    ) -> Result<String, AppError> {
        Ok(String::new())
    }
}

fn test_auth() -> AuthContext {
    AuthContext::new(UserId::from(Uuid::nil()), SubjectKind::User)
        .with_actor_id(ActorId::new(Uuid::nil()))
        .with_request_id("admin-port-contract")
}

fn memory_storage() -> StorageContext {
    let memory_state = Arc::new(RwLock::new(MemoryState::default()));
    let api_keys = Arc::new(RwLock::new(BTreeMap::new()));
    let api_key_hashes = Arc::new(RwLock::new(BTreeMap::new()));
    StorageContext::from_parts(StorageContextParts {
        infra: StorageInfra {
            postgres_health: None,
            postgres_configured: false,
            uses_memory_adapters: StorageInfra::memory_adapters_flag(true),
            max_upload_file_size_bytes: 10 * 1024 * 1024,
        },
        stores: StorageStores {
            document_store: None,
            auth_store: None,
            admin_store: Some(Arc::new(MemoryAdminStore::new(
                memory_state.clone(),
                api_keys.clone(),
                api_key_hashes.clone(),
            ))),
            billing_quota: None,
            billing_store: None,
            share_store: None,
            chat_persistence: None,
        },
        memory: MemoryStateHandles {
            inner: memory_state,
            api_keys,
            api_key_hashes,
        },
        objects: ObjectStoreConfig {
            object_store: Arc::new(TestObjectStore),
            public_base_url: "http://localhost".to_string(),
            object_root: "/tmp/avrag-admin-test".to_string(),
            upload_expire_sec: 3600,
            download_expire_sec: 3600,
        },
    })
}

fn storage_with_admin_store(store: Arc<dyn AdminStorePort>) -> StorageContext {
    StorageContext::from_parts(StorageContextParts {
        infra: StorageInfra {
            postgres_health: None,
            postgres_configured: false,
            uses_memory_adapters: StorageInfra::memory_adapters_flag(false),
            max_upload_file_size_bytes: 10 * 1024 * 1024,
        },
        stores: StorageStores {
            document_store: None,
            auth_store: None,
            admin_store: Some(store),
            billing_quota: None,
            billing_store: None,
            share_store: None,
            chat_persistence: None,
        },
        memory: MemoryStateHandles {
            inner: Arc::new(RwLock::new(MemoryState::default())),
            api_keys: Arc::new(RwLock::new(BTreeMap::new())),
            api_key_hashes: Arc::new(RwLock::new(BTreeMap::new())),
        },
        objects: ObjectStoreConfig {
            object_store: Arc::new(TestObjectStore),
            public_base_url: "http://localhost".to_string(),
            object_root: "/tmp/avrag-admin-test".to_string(),
            upload_expire_sec: 3600,
            download_expire_sec: 3600,
        },
    })
}

#[tokio::test]
async fn memory_mode_mark_all_notifications_read_is_user_scoped_and_idempotent() {
    let admin = AdminContext::new();
    let storage = memory_storage();
    let auth = test_auth();
    let user_id = auth.actor_id().unwrap().into_uuid();
    let other_user_id = Uuid::new_v4();

    let row = |uid: Uuid, tag: &str| NotificationRow {
        id: format!("n-{tag}"),
        owner_user_id: uid.to_string(),
        user_id: uid.to_string(),
        event_type: "test".to_string(),
        title: tag.to_string(),
        body: "body".to_string(),
        data: BTreeMap::new(),
        read_at: None,
        created_at: "2026-01-01T00:00:00Z".to_string(),
        updated_at: "2026-01-01T00:00:00Z".to_string(),
    };
    {
        let mut state = storage.memory().inner.write().await;
        state.notifications.push(row(user_id, "a"));
        state.notifications.push(row(user_id, "b"));
        state.notifications.push(row(other_user_id, "other"));
    }

    admin
        .mark_all_notifications_read(&auth, &storage)
        .await
        .unwrap();
    let mine = admin
        .list_notifications(&auth, &storage, 10, 0)
        .await
        .unwrap();
    assert_eq!(mine.len(), 2);
    assert!(mine.iter().all(|item| item.read_at.is_some()));
    {
        let state = storage.memory().inner.read().await;
        let other = state
            .notifications
            .iter()
            .find(|item| item.user_id == other_user_id.to_string())
            .unwrap();
        assert!(other.read_at.is_none(), "other user's row must stay unread");
    }

    admin
        .mark_all_notifications_read(&auth, &storage)
        .await
        .unwrap();
}

#[tokio::test]
async fn memory_mode_preferences_round_trip_via_memory_admin_store() {
    let admin = AdminContext::new();
    let storage = memory_storage();
    let auth = test_auth();
    let user_id = auth.actor_id().unwrap().into_uuid();

    let mut prefs = UserPreferences::default();
    prefs
        .dashboard
        .favorite_workspace_ids
        .push("nb-contract-test".to_string());

    admin
        .save_user_preferences(&auth, &storage, user_id, &prefs)
        .await
        .unwrap();
    let loaded = admin
        .load_user_preferences(&auth, &storage, user_id)
        .await
        .unwrap();
    assert_eq!(
        loaded.dashboard.favorite_workspace_ids,
        vec!["nb-contract-test".to_string()]
    );
}

#[tokio::test]
async fn admin_store_port_is_used_when_wired() {
    let recorder = Arc::new(RecordingAdminStore::default());
    let reads = recorder.preference_reads.clone();
    let storage = storage_with_admin_store(recorder);
    let admin = AdminContext::new();
    let auth = test_auth();
    let user_id = auth.actor_id().unwrap().into_uuid();

    let prefs = admin
        .load_user_preferences(&auth, &storage, user_id)
        .await
        .unwrap();
    assert!(prefs.dashboard.favorite_workspace_ids.is_empty());
    assert_eq!(
        reads.load(std::sync::atomic::Ordering::SeqCst),
        1,
        "load_user_preferences should delegate to AdminStorePort"
    );
}

#[tokio::test]
async fn memory_mode_api_keys_use_in_memory_map() {
    let admin = AdminContext::new();
    let storage = memory_storage();
    let auth = test_auth();
    let workspace_id = Uuid::new_v4().to_string();

    let created = admin
        .create_api_key(
            &auth,
            &storage,
            &workspace_id,
            CreateApiKeyRequest {
                name: "test-key".to_string(),
                permissions: vec!["query".to_string()],
                rate_limit_rpm: Some(30),
                expires_at: None,
            },
        )
        .await
        .unwrap();

    let listed = admin
        .list_api_keys(&auth, &storage, &workspace_id)
        .await
        .unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, created.api_key.id);
}

/// A profile store that returns a pre-seeded row and records the upserted row, so a test can
/// assert the cadence clock (`inferred_at`) survives an admin preferences save.
#[derive(Clone, Default)]
struct SeededProfileAdminStore {
    seeded_inferred_at: Arc<Mutex<Option<chrono::DateTime<chrono::Utc>>>>,
    upserted: Arc<Mutex<Option<UserProfileRow>>>,
}

#[async_trait]
impl AdminStorePort for SeededProfileAdminStore {
    async fn get_user_profile(
        &self,
        _auth: &AuthContext,
        _user_id: Uuid,
    ) -> Result<Option<UserProfileRow>, AppError> {
        Ok(self.seeded_inferred_at.lock().unwrap().map(|inferred_at| {
            UserProfileRow {
                user_id: Uuid::nil(),
                owner_user_id: UserId::from(Uuid::nil()),
                expertise_domains: vec![],
                preferred_answer_style: None,
                frequently_asked_topics: vec![],
                custom_preferences: serde_json::json!({}),
                structured_profile: serde_json::json!({}),
                inferred_at,
                inference_version: "seeded".to_string(),
            }
        }))
    }

    async fn upsert_user_profile(
        &self,
        _auth: &AuthContext,
        profile: &UserProfileRow,
    ) -> Result<(), AppError> {
        *self.upserted.lock().unwrap() = Some(profile.clone());
        Ok(())
    }

    async fn list_api_keys(
        &self,
        _auth: &AuthContext,
        _workspace_id: Option<Uuid>,
    ) -> Result<Vec<ApiKeyRow>, AppError> {
        Ok(Vec::new())
    }

    async fn create_api_key(
        &self,
        _auth: &AuthContext,
        _workspace_id: Option<Uuid>,
        _name: &str,
        _permissions: &[String],
        _rate_limit_rpm: i32,
        _expires_at: Option<chrono::DateTime<chrono::Utc>>,
    ) -> Result<common::CreateApiKeyResponse, AppError> {
        Err(AppError::internal("not implemented"))
    }

    async fn revoke_api_key(
        &self,
        _auth: &AuthContext,
        _workspace_id: Option<Uuid>,
        _key_id: Uuid,
    ) -> Result<bool, AppError> {
        Ok(false)
    }

    async fn list_notifications(
        &self,
        _auth: &AuthContext,
        _user_id: Uuid,
        _limit: usize,
        _offset: usize,
    ) -> Result<Vec<NotificationRow>, AppError> {
        Ok(Vec::new())
    }

    async fn mark_notification_read(
        &self,
        _auth: &AuthContext,
        _user_id: Uuid,
        _notification_id: Uuid,
    ) -> Result<bool, AppError> {
        Ok(false)
    }

    async fn mark_all_notifications_read(
        &self,
        _auth: &AuthContext,
        _user_id: Uuid,
    ) -> Result<usize, AppError> {
        Ok(0)
    }

    async fn broadcast_notification(
        &self,
        _auth: &AuthContext,
        _event_type: &str,
        _title: &str,
        _body: &str,
        _data: serde_json::Value,
    ) -> Result<usize, AppError> {
        Ok(0)
    }


    async fn submit_feedback(
        &self,
        _auth: &AuthContext,
        _user_id: Uuid,
        kind: &str,
        message: &str,
        _page_url: &str,
        _locale: &str,
        _app_version: &str,
    ) -> Result<common::FeedbackRow, AppError> {
        Ok(common::FeedbackRow {
            id: "fb-test".to_string(),
            owner_user_id: String::new(),
            user_id: String::new(),
            kind: kind.to_string(),
            message: message.to_string(),
            page_url: String::new(),
            locale: String::new(),
            app_version: String::new(),
            created_at: String::new(),
        })
    }

    async fn list_feedback(
        &self,
        _auth: &AuthContext,
        _limit: usize,
        _offset: usize,
    ) -> Result<Vec<common::FeedbackRow>, AppError> {
        Ok(vec![])
    }

    async fn ensure_admin_access(&self, _auth: &AuthContext) -> Result<(), AppError> {
        Ok(())
    }

    async fn billing_overview(
        &self,
        _auth: &AuthContext,
    ) -> Result<app_core::AdminBillingOverview, AppError> {
        Ok(app_core::AdminBillingOverview {
            active_subscriptions: 0,
            past_due_subscriptions: 0,
            unpaid_subscriptions: 0,
            canceled_subscriptions: 0,
        })
    }

    async fn rag_health(
        &self,
        _auth: &AuthContext,
    ) -> Result<app_core::AdminRagHealthStatus, AppError> {
        Ok(app_core::AdminRagHealthStatus {
            failed_documents: 0,
            queued_tasks: 0,
            processing_tasks: 0,
            dead_letter_tasks: 0,
            recent_guard_events: 0,
        })
    }

    async fn worker_status(
        &self,
        _auth: &AuthContext,
    ) -> Result<app_core::AdminWorkerStatus, AppError> {
        Ok(app_core::AdminWorkerStatus {
            runtime_mode: "memory",
            queued_tasks: 0,
            processing_tasks: 0,
            dead_letter_tasks: 0,
            failed_documents: 0,
        })
    }

    async fn degradation_status(
        &self,
        _auth: &AuthContext,
    ) -> Result<app_core::AdminDegradationStatus, AppError> {
        Ok(app_core::AdminDegradationStatus {
            failed_documents: 0,
            recent_guard_events: 0,
            share_access_events: 0,
        })
    }

    async fn list_feature_flags(
        &self,
        _auth: &AuthContext,
    ) -> Result<Vec<app_core::AdminFeatureFlagEntry>, AppError> {
        Ok(Vec::new())
    }

    async fn list_feature_flag_change_requests(
        &self,
        _auth: &AuthContext,
        _status: Option<&str>,
    ) -> Result<Vec<app_core::AdminFeatureFlagChangeRequest>, AppError> {
        Ok(Vec::new())
    }

    async fn create_feature_flag_change_request(
        &self,
        _auth: &AuthContext,
        _key: &str,
        _enabled: bool,
        _reason: &str,
    ) -> Result<app_core::AdminFeatureFlagChangeRequest, AppError> {
        Err(AppError::internal("not implemented"))
    }

    async fn review_feature_flag_change_request(
        &self,
        _auth: &AuthContext,
        _request_id: &str,
        _approved: bool,
        _review_note: Option<&str>,
    ) -> Result<app_core::AdminFeatureFlagChangeRequest, AppError> {
        Err(AppError::internal("not implemented"))
    }

    async fn list_accounts(
        &self,
        _auth: &AuthContext,
        _page: usize,
        _per_page: usize,
    ) -> Result<Vec<app_core::AdminAccountInfo>, AppError> {
        Ok(Vec::new())
    }

    async fn get_account(
        &self,
        _auth: &AuthContext,
        _org_id: UserId,
    ) -> Result<app_core::AdminAccountInfo, AppError> {
        Err(AppError::not_found(
            "org_not_found",
            "Organization not found",
        ))
    }

    async fn list_users(
        &self,
        _auth: &AuthContext,
        _org_id: UserId,
    ) -> Result<Vec<app_core::AdminUserInfo>, AppError> {
        Ok(Vec::new())
    }

    async fn delete_user(
        &self,
        _auth: &AuthContext,
        _org_id: UserId,
        _user_id: Uuid,
    ) -> Result<(), AppError> {
        Ok(())
    }

    async fn get_usage(
        &self,
        _auth: &AuthContext,
        _org_id: UserId,
        _period: &str,
    ) -> Result<app_core::AdminUsageStats, AppError> {
        Err(AppError::not_found(
            "org_not_found",
            "Organization not found",
        ))
    }

    async fn set_account_blocked(
        &self,
        _auth: &AuthContext,
        _org_id: UserId,
        _blocked: bool,
    ) -> Result<(), AppError> {
        Ok(())
    }

    async fn list_audit_logs(
        &self,
        _auth: &AuthContext,
        _query: &app_core::AdminAuditLogQuery,
    ) -> Result<app_core::AdminAuditLogPage, AppError> {
        Ok(app_core::AdminAuditLogPage {
            items: Vec::new(),
            total: 0,
            page: 1,
            per_page: 50,
        })
    }

    async fn export_audit_logs_csv(
        &self,
        _auth: &AuthContext,
        _query: &app_core::AdminAuditLogQuery,
    ) -> Result<String, AppError> {
        Ok(String::new())
    }
}

#[tokio::test]
async fn admin_preferences_save_preserves_profile_cadence_clock() {
    // An admin/explicit-preference save must not reset the profile's `inferred_at`
    // to now: that would starve the dream-v2 writer's 24h cadence gate.
    let store = Arc::new(SeededProfileAdminStore::default());
    let seeded_at = chrono::Utc::now() - chrono::Duration::hours(25);
    *store.seeded_inferred_at.lock().unwrap() = Some(seeded_at);
    let storage = storage_with_admin_store(store.clone());
    let admin = AdminContext::new();
    let auth = test_auth();
    let user_id = auth.actor_id().unwrap().into_uuid();

    let prefs = UserPreferences::default();
    admin
        .save_user_preferences(&auth, &storage, user_id, &prefs)
        .await
        .unwrap();

    let upserted = store
        .upserted
        .lock()
        .unwrap()
        .clone()
        .expect("save_user_preferences must upsert a profile");
    assert_eq!(
        upserted.inferred_at, seeded_at,
        "admin save must carry the existing inferred_at through, not reset the cadence clock"
    );
}
