use std::sync::Arc;

use avrag_rag_core_ports::{ChatPersistencePort, JevPort};

use crate::ports::ContentStore;

/// Configuration for the RAG runtime (ports only — no avrag-llm concrete types).
#[derive(Clone)]
pub struct RagConfig {
    /// Content store for sparse retrieval helpers and document lookups.
    pub content_store: Option<Arc<dyn ContentStore>>,
    /// Chat/session persistence for agent tools when not wired directly on the loop.
    pub chat_persistence: Option<Arc<dyn ChatPersistencePort>>,
    /// Jev System One access for `route`/`judge` ops (ADR-0012). Absent →
    /// those ops answer "jev not configured"; facet/read stay available.
    pub jev: Option<Arc<dyn JevPort>>,
}

impl RagConfig {
    pub fn new_for_data_plane(content_store: Option<Arc<dyn ContentStore>>) -> Self {
        Self {
            content_store,
            chat_persistence: None,
            jev: None,
        }
    }

    pub fn with_chat_persistence(
        mut self,
        chat_persistence: Option<Arc<dyn ChatPersistencePort>>,
    ) -> Self {
        self.chat_persistence = chat_persistence;
        self
    }

    pub fn with_jev(mut self, jev: Option<Arc<dyn JevPort>>) -> Self {
        self.jev = jev;
        self
    }
}
