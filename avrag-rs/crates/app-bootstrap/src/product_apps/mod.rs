//! Product Apps (ADR-0007) — use-case entry points assembled by AppState (composition root).
//!
//! **Freeze:** do not add business methods on AppState; add them on the relevant `*App` here
//! (or in domain crates behind the App).
//!
//! **Execute:** only `conversation().execute[_stream]` (chat/rag/search; write rejected).
//! AgentApp = sessions/search/tools. Domain pipelines own `PipelineLane` internals.
//!
//! Product accessors: `conversation()`, `workspace()`, `share()`, `billing_api()`,
//! `prefs()`, `admin_api()`, `admin_ops()`, `agent()`, `desktop_api()`.

mod admin;
mod admin_ops;
mod agent;
mod billing;
mod conversation;
mod desktop;
mod prefs;
mod share;
mod workspace;
mod workspace_publish;

pub use admin::AdminApp;
pub use admin_ops::AdminOpsApp;
pub use agent::AgentApp;
pub use billing::BillingApp;
pub use conversation::ConversationApp;
pub use desktop::DesktopApp;
pub use prefs::PrefsApp;
pub use share::ShareApp;
pub use workspace::WorkspaceApp;
pub use workspace_publish::WorkspacePublishRuntime;

use contracts::auth_runtime::UserId;
use uuid::Uuid;

use super::app_state::AppState;

/// Validated workspace / org API key (middleware auth path).
#[derive(Debug, Clone)]
pub struct WorkspaceApiKeyAuth {
    pub key_id: Uuid,
    pub owner_user_id: UserId,
    pub workspace_id: Option<Uuid>,
    pub permissions: Vec<String>,
    pub rate_limit_rpm: u32,
}

impl AppState {
    /// Single conversation execute entry (chat/rag/search; write rejected at boundary).
    pub fn conversation(&self) -> ConversationApp<'_> {
        ConversationApp { chat: &self.chat }
    }

    /// Workspace / documents product App.
    pub fn workspace(&self) -> WorkspaceApp<'_> {
        WorkspaceApp {
            docs: &self.documents,
            auth: &self.auth,
            storage: &self.storage,
            billing: &self.billing,
            analytics: &self.analytics,
            publish: &self.publish,
            quick_chat_llm: self.quick_chat_llm.as_ref(),
        }
    }

    /// Share / collab product App.
    pub fn share(&self) -> ShareApp<'_> {
        ShareApp {
            auth: &self.auth,
            storage: &self.storage,
            docs: &self.documents,
        }
    }

    /// Billing product App (`billing()` is reserved for raw BillingContext).
    pub fn billing_api(&self) -> BillingApp<'_> {
        BillingApp {
            auth: &self.auth,
            storage: &self.storage,
            postgres: self.postgres.clone(),
        }
    }

    /// Prefs product App.
    pub fn prefs(&self) -> PrefsApp<'_> {
        PrefsApp {
            admin: &self.admin,
            auth: &self.auth,
            storage: &self.storage,
        }
    }

    /// Admin API keys / notifications product App.
    pub fn admin_api(&self) -> AdminApp<'_> {
        AdminApp {
            admin: &self.admin,
            auth: &self.auth,
            storage: &self.storage,
            postgres: self.postgres.clone(),
        }
    }

    /// Super-admin / ops console product App.
    pub fn admin_ops(&self) -> AdminOpsApp<'_> {
        AdminOpsApp {
            auth: &self.auth,
            store: self.storage.admin_store(),
        }
    }

    /// Agent product App (sessions / search / citations / runtime tools / usage).
    pub fn agent(&self) -> AgentApp<'_> {
        AgentApp { chat: &self.chat }
    }

    /// Desktop product App (W2: relay token mint/list/revoke + relay guard resolve).
    pub fn desktop_api(&self) -> DesktopApp<'_> {
        DesktopApp {
            auth: &self.auth,
            store: self.desktop_token_store.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::AppState;
    use app_core::AppConfig;
    use contracts::chat::ChatRequest;

    fn empty_chat_req(agent_type: &str) -> ChatRequest {
        ChatRequest {
            query: String::new(),
            workspace_id: None,
            session_id: None,
            agent_type: agent_type.to_string(),
            capabilities: None,
            client_context: None,
            client_ip: None,
            source_type: None,
            source_token: None,
            doc_scope: vec![],
            messages: vec![],
            stream: false,
            debug: false,
            language: None,
            format_hint: None,
            attachments: Vec::new(),
            turnstile_token: None,
        }
    }

    #[test]
    fn composition_root_exposes_product_apps() {
        let state = AppState::new(AppConfig::default());
        let _ = state.workspace();
        let _ = state.share();
        let _ = state.billing_api();
        let _ = state.prefs();
        let _ = state.admin_api();
        let _ = state.admin_ops();
        let _ = state.agent();
        let _ = state.desktop_api();
        let _ = state.conversation();
        assert!(app_chat::is_write_agent_type("Write"));
    }

    #[tokio::test]
    async fn conversation_rejects_write_agent_type() {
        let state = AppState::new(AppConfig::default());
        let conv = state.conversation();
        let mut req = empty_chat_req("write");
        req.query = "hello".into();
        let write_err = conv
            .execute(req)
            .await
            .expect_err("product boundary rejects write");
        assert_eq!(write_err.code(), "write_mode_disabled");
    }

    #[tokio::test]
    async fn conversation_routes_chat_on_real_path() {
        let state = AppState::new(AppConfig::default());
        let chat_err = state
            .conversation()
            .execute(empty_chat_req("chat"))
            .await
            .expect_err("empty chat query");
        assert_eq!(chat_err.code(), "query_required");
    }

    #[tokio::test]
    async fn pipeline_defends_agent_lane_against_write_agent_type() {
        let state = AppState::new(AppConfig::default());
        let mut req = empty_chat_req("write");
        req.query = "hello".into();
        let err = state
            .chat
            .execute_chat(req)
            .await
            .expect_err("agent pipeline rejects write agent_type");
        assert_eq!(err.code(), "use_write_entry");
    }

    #[tokio::test]
    async fn conversation_rejects_write_refine_as_user_agent_type() {
        let state = AppState::new(AppConfig::default());
        let mut req = empty_chat_req("write_refine");
        req.query = "should not enter chat or write pipeline".into();
        let err = state
            .conversation()
            .execute(req)
            .await
            .expect_err("write_refine is not a user mode");
        assert_eq!(err.code(), "write_refine_not_user_mode");
        assert!(app_chat::is_reserved_internal_agent_type("write_refine"));
        assert!(app_chat::is_reserved_internal_agent_type("Write_Refine"));
        assert!(!app_chat::is_reserved_internal_agent_type("write"));
    }
}
