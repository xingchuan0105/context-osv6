#[derive(Debug, Clone)]
pub struct PgvectorConfig {
    /// Session `hnsw.ef_search` (optional).
    pub hnsw_ef_search: Option<u32>,
}

impl Default for PgvectorConfig {
    fn default() -> Self {
        Self {
            hnsw_ef_search: Some(40),
        }
    }
}
