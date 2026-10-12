use async_trait::async_trait;

pub mod chat_persistence;
pub mod embedding;
pub mod jev;
pub mod llm_types;
pub mod memory_cache;
pub mod port_rows;
pub mod stage_document;

pub use chat_persistence::{
    AppendChatTurn, ChatCatalogPort, ChatContentPort, ChatPersistencePort, ChatSideEffectPort,
    MessagePort, ProfilePort, SessionPort,
};
pub use embedding::{
    EmbeddingPort, MultiModalEmbeddingInput, MultiModalRerankDocument, PlannerPort, RerankPort,
    RerankResult,
};
pub use jev::{facet_catalog, runtime_strings, safety_catalog, JevError, JevPort, JevResponse, NoulCriteria, NoulQuestion, RuntimeStrings, SAFETY_THETA};
pub use llm_types::{LlmUsage, SynthesisOutput};
pub use memory_cache::MemoryCache;
pub use port_rows::{
    ConversationHistoryHit, ConversationHistoryScope, DocumentAssetRow, MultimodalChunkRow,
    NotificationCreateParams, UserProfileRow,
};
pub use stage_document::StageDocumentPort;

/// Object-safe string cache (JSON serialization stays at the call site).
#[async_trait]
pub trait CachePort: Send + Sync {
    async fn get(&self, key: &str) -> Option<String>;
    async fn set(&self, key: &str, value: &str, ttl_secs: u64) -> Result<(), String>;
}
