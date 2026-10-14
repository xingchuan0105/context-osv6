use std::sync::Arc;

use app_core::StorageContext;
use avrag_storage_pg::PgAppRepository;
use contracts::auth_runtime::AuthContext;

use crate::adapters::RedisRateLimitBackend;
use crate::services::PasswordResetService;

/// Application composition root (ADR-0007).
///
/// **Product API:** assemble faces via `conversation` / `agent` / `workspace` / `share` /
/// `billing_api` / `prefs` / `admin_*` (see `crate::product_apps`). Do **not** add new
/// business methods here — put use-cases on Product Apps or domain crates.
///
/// **Infra:** fields below are shared runtime handles used by face assembly and bootstrap.
/// Prefer Product Apps from transport/MCP; use raw accessors only for middleware/tests.
#[derive(Clone)]
pub struct AppState {
    pub(crate) auth: AuthContext,
    pub(crate) storage: StorageContext,
    pub(crate) llm_ctx: app_chat::LlmContext,
    /// Flash-nonthinking lane (QUICK_CHAT_LLM_*): cheap one-shot calls such as
    /// workspace source grouping. `None` when the lane is unconfigured.
    pub(crate) quick_chat_llm: Option<avrag_llm::LlmClient>,
    pub(crate) orchestrator: app_chat::OrchestratorContext,
    pub(crate) analytics: app_core::AnalyticsServiceCtx,
    pub(crate) billing: app_billing::BillingContext,
    pub(crate) admin: app_admin::AdminContext,
    pub(crate) documents: app_documents::DocumentContext,
    pub(crate) chat: app_chat::ChatContext,
    pub(crate) postgres: Option<Arc<PgAppRepository>>,
    pub(crate) desktop_token_store: Arc<dyn app_core::DesktopTokenStorePort>,
    pub(crate) publish: crate::WorkspacePublishRuntime,
    pub(crate) redis_url: String,
    pub(crate) rate_limit_backend: Option<Arc<RedisRateLimitBackend>>,
    pub(crate) password_reset_service: PasswordResetService,
}

pub use app_core::{MemoryState, RetrievedContext, StoredDocument};
