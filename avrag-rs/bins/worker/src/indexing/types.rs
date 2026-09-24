use uuid::Uuid;

#[derive(Clone)]
pub struct StoredMultimodalChunk {
    pub chunk_id: Uuid,
    pub asset_id: Uuid,
    pub image_path: String,
    pub caption: Option<String>,
    pub context_text: String,
    pub page: Option<i64>,
    pub chunk_type: String,
    pub parser_backend: String,
    pub source_locator: Option<serde_json::Value>,
}
