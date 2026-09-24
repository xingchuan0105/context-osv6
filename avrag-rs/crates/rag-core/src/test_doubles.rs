//! Shared test doubles for rag-core.

use crate::RagConfig;

pub fn test_rag_config() -> RagConfig {
    RagConfig::new_for_data_plane(None)
}
