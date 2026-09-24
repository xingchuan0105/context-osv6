use std::sync::Arc;

use avrag_rag_core_ports::ChatPersistencePort;

use crate::ports::ContentStore;

/// Configuration for the RAG runtime (ports only — no avrag-llm concrete types).
#[derive(Clone)]
pub struct RagConfig {
    /// Content store for sparse retrieval helpers and document lookups.
    pub content_store: Option<Arc<dyn ContentStore>>,
    /// Chat/session persistence for agent tools when not wired directly on the loop.
    pub chat_persistence: Option<Arc<dyn ChatPersistencePort>>,
}

impl RagConfig {
    pub fn new_for_data_plane(content_store: Option<Arc<dyn ContentStore>>) -> Self {
        Self {
            content_store,
            chat_persistence: None,
        }
    }

    pub fn with_chat_persistence(
        mut self,
        chat_persistence: Option<Arc<dyn ChatPersistencePort>>,
    ) -> Self {
        self.chat_persistence = chat_persistence;
        self
    }
}
