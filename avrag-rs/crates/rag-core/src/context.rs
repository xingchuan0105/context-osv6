use contracts::chat::ChatMessage;
use serde::{Deserialize, Serialize};

/// Session context loaded from storage
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionContext {
    /// Recent chat messages in the session
    pub messages: Vec<ChatMessage>,
}
