use contracts::{
    chat::{AnswerBlock, ChatMessage, ToolResult},
    workspaces::{ChatSession, ConversationScopeKind},
};
use std::collections::HashMap;
use web_sdk::ActivityEntry;

#[derive(Debug, Clone, PartialEq)]
pub struct ConversationMessage {
    pub id: String,
    pub session_id: Option<String>,
    pub message_id: Option<i64>,
    pub role: MessageRole,
    pub content: String,
    pub attachment_names: Vec<String>,
    pub answer_blocks: Vec<AnswerBlock>,
    pub reasoning: Option<String>,
    /// Done 落定时的本轮耗时（秒），供「已思考 · 用时 Xs」条展示；
    /// 历史回放没有计时，为 None 时只显示「已思考」。
    pub thinking_secs: Option<u32>,
    /// 本轮过程活动（随消息落库，终态折叠条展开可见）
    pub activities: Vec<ActivityEntry>,
    pub citations: Vec<serde_json::Value>,
    pub degrade_reasons: Vec<String>,
    pub guarded: bool,
    /// D4 续接游标：本轮检索降级收尾（截断/耗尽）时服务端在 turn_metadata
    /// 或 Done 载荷中给出，渲染为「继续检索」快捷入口
    pub resume_state: Option<serde_json::Value>,
    pub created_at: String,
}

impl ConversationMessage {
    pub fn from_wire(message: &ChatMessage) -> Option<Self> {
        let role = match message.role.as_str() {
            "user" => MessageRole::User,
            "assistant" => MessageRole::Assistant,
            _ => return None,
        };
        Some(Self {
            id: message.id.to_string(),
            session_id: Some(message.session_id.clone()),
            message_id: Some(message.id),
            role,
            content: message.content.clone(),
            attachment_names: message.turn_metadata.as_ref().and_then(|meta| meta.get("attachment_names"))
                .and_then(|names| serde_json::from_value(names.clone()).ok()).unwrap_or_default(),
            answer_blocks: message.answer_blocks.clone(),
            reasoning: None,
            thinking_secs: None,
            activities: Vec::new(),
            citations: repair_citations(
                message
                    .citations
                    .iter()
                    .filter_map(|citation| serde_json::to_value(citation).ok())
                    .collect(),
                &message.tool_results,
            ),
            degrade_reasons: Vec::new(),
            guarded: false,
            resume_state: message
                .turn_metadata
                .as_ref()
                .and_then(|meta| meta.get("resume_state"))
                .cloned()
                .filter(|v| !v.is_null()),
            created_at: message.created_at.clone(),
        })
    }
}

/// 历史消息修复：旧 turn 的 citation.doc_id 可能是 chunk_id 冒充的
/// （doc_read chunks 无 doc_id 时的旧 fallback），preview/page 亦为空。
/// 同消息 tool_results.data 含顶层 doc_id 与 chunks 正文坐标——
/// 建 chunk_id→{doc_id,preview,page} 映射回填；新数据映射到同值，幂等。
fn repair_citations(
    citations: Vec<serde_json::Value>,
    tool_results: &[ToolResult],
) -> Vec<serde_json::Value> {
    let mut by_chunk: HashMap<String, serde_json::Value> = HashMap::new();
    for result in tool_results {
        let Some(data) = result.data.as_ref() else {
            continue;
        };
        let Some(doc) = data.get("doc_id").and_then(|v| v.as_str()) else {
            continue;
        };
        let Some(chunks) = data.get("chunks").and_then(|v| v.as_array()) else {
            continue;
        };
        let base = data.get("offset").and_then(|v| v.as_i64()).unwrap_or(0);
        let body = data.get("text").and_then(|v| v.as_str()).unwrap_or("");
        for chunk in chunks {
            let Some(id) = chunk.get("chunk_id").and_then(|v| v.as_str()) else {
                continue;
            };
            let start = chunk.get("offset").and_then(|v| v.as_i64()).unwrap_or(0) - base;
            let len = chunk.get("len").and_then(|v| v.as_i64()).unwrap_or(0);
            let preview: String = if start >= 0 && len > 0 {
                body.chars()
                    .skip(start as usize)
                    .take(len as usize)
                    .take(200)
                    .collect()
            } else {
                String::new()
            };
            let page = chunk
                .get("source_locator")
                .and_then(|l| l.get("page"))
                .cloned()
                .unwrap_or(serde_json::Value::Null);
            by_chunk.insert(
                id.to_string(),
                serde_json::json!({"doc_id": doc, "preview": preview, "page": page}),
            );
        }
    }
    if by_chunk.is_empty() {
        return citations;
    }
    citations
        .into_iter()
        .map(|mut citation| {
            let Some(repair) = citation
                .get("chunk_id")
                .and_then(|v| v.as_str())
                .and_then(|id| by_chunk.get(id))
            else {
                return citation;
            };
            if let Some(doc) = repair.get("doc_id").and_then(|v| v.as_str()) {
                // doc_name 同样可能是毒化的旧 doc_id/读窗 id——回填真实文档 id，
                // 由资料列表解析出文件名（解析不到时渲染层按「来源」回落）
                let name_stale = citation
                    .get("doc_name")
                    .and_then(|v| v.as_str())
                    .is_none_or(|name| {
                        name.is_empty()
                            || Some(name) == citation.get("doc_id").and_then(|v| v.as_str())
                            || Some(name) == citation.get("chunk_id").and_then(|v| v.as_str())
                    });
                if name_stale {
                    citation["doc_name"] = serde_json::json!(doc);
                }
                citation["doc_id"] = serde_json::json!(doc);
            }
            let empty_preview = citation
                .get("preview")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .is_empty();
            if empty_preview
                && let Some(preview) = repair
                    .get("preview")
                    .and_then(|v| v.as_str())
                    .filter(|p| !p.is_empty())
            {
                citation["preview"] = serde_json::json!(preview);
            }
            let missing_page = citation.get("page").is_none_or(|v| v.is_null());
            if missing_page && let Some(page) = repair.get("page").filter(|p| !p.is_null()) {
                citation["page"] = page.clone();
            }
            citation
        })
        .collect()
}

pub fn messages_from_wire(messages: &[ChatMessage]) -> Vec<ConversationMessage> {
    messages
        .iter()
        .filter_map(ConversationMessage::from_wire)
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MessageRole {
    User,
    Assistant,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ActiveConversation {
    pub session_id: Option<String>,
    pub workspace_id: Option<String>,
    pub model_role: String,
    pub scope_kind: ConversationScopeKind,
    pub messages: Vec<ConversationMessage>,
}

impl Default for ActiveConversation {
    fn default() -> Self {
        Self {
            session_id: None,
            workspace_id: None,
            model_role: "quick_chat".to_string(),
            scope_kind: ConversationScopeKind::Personal,
            messages: Vec::new(),
        }
    }
}

pub struct ConversationManager {
    pub active: ActiveConversation,
    pub session_list: Vec<ChatSession>,
    /// 会话身份纪元计数器（切换会话时递增，防止跨会话串流）
    pub conversation_epoch: u64,
}

impl ConversationManager {
    pub fn new() -> Self {
        Self {
            active: ActiveConversation::default(),
            session_list: Vec::new(),
            conversation_epoch: 0,
        }
    }

    /// 新建个人对话（Canonical /chat：workspace_id 为空，不暗建项目）
    pub fn new_personal_chat(&mut self, model_role: Option<&str>) {
        self.conversation_epoch += 1;
        self.active = ActiveConversation {
            session_id: None,
            workspace_id: None,
            model_role: model_role.unwrap_or("quick_chat").to_string(),
            scope_kind: ConversationScopeKind::Personal,
            messages: Vec::new(),
        };
    }

    /// 恢复已有个人对话（Canonical /chat/:sessionId，尚无列表元数据时）
    pub fn switch_to_personal_session(&mut self, session_id: &str) {
        self.conversation_epoch += 1;
        self.active = ActiveConversation {
            session_id: Some(session_id.to_string()),
            workspace_id: None,
            model_role: self.active.model_role.clone(),
            scope_kind: ConversationScopeKind::Personal,
            messages: Vec::new(),
        };
    }

    /// 恢复已有会话，保留 wire 上的 workspace / scope / model_role。
    pub fn switch_to_session(&mut self, session: &ChatSession) {
        self.conversation_epoch += 1;
        self.active = ActiveConversation {
            session_id: Some(session.id.clone()),
            workspace_id: session.workspace_id.clone(),
            model_role: session.model_role.clone(),
            scope_kind: session.scope_kind,
            messages: Vec::new(),
        };
    }

    /// 切换到项目上下文（项目默认为 agent，递增 epoch）
    pub fn switch_to_workspace(&mut self, workspace_id: &str, session_id: Option<&str>) {
        self.conversation_epoch += 1;
        self.active = ActiveConversation {
            session_id: session_id.map(|s| s.to_string()),
            workspace_id: Some(workspace_id.to_string()),
            model_role: "agent".to_string(),
            scope_kind: ConversationScopeKind::Workspace,
            messages: Vec::new(),
        };
    }

    /// 记录用户提问
    pub fn append_user_message(&mut self, text: &str) {
        let sid = self.active.session_id.clone();
        self.active.messages.push(ConversationMessage {
            id: format!("msg-user-{}", self.active.messages.len() + 1),
            session_id: sid,
            message_id: None,
            role: MessageRole::User,
            attachment_names: Vec::new(),
            content: text.to_string(),
            answer_blocks: Vec::new(),
            reasoning: None,
            thinking_secs: None,
            activities: Vec::new(),
            citations: Vec::new(),
            degrade_reasons: Vec::new(),
            guarded: false,
            resume_state: None,
            created_at: "now".to_string(),
        });
    }

    /// 记录助手终答。`message_id` 来自 Done 载荷的服务端权威值——丢失它会让
    /// 刚完成的回答在重载历史之前没有 feedback 入口。
    #[allow(clippy::too_many_arguments)]
    pub fn append_assistant_message(
        &mut self,
        text: &str,
        answer_blocks: Vec<AnswerBlock>,
        reasoning: Option<&str>,
        activities: Vec<ActivityEntry>,
        citations: Vec<serde_json::Value>,
        degrade_reasons: Vec<String>,
        guarded: bool,
        message_id: Option<i64>,
        resume_state: Option<serde_json::Value>,
    ) {
        let sid = self.active.session_id.clone();
        self.active.messages.push(ConversationMessage {
            id: format!("msg-assistant-{}", self.active.messages.len() + 1),
            session_id: sid,
            message_id,
            role: MessageRole::Assistant,
            attachment_names: Vec::new(),
            content: text.to_string(),
            answer_blocks,
            reasoning: reasoning.map(|s| s.to_string()),
            thinking_secs: None,
            activities,
            citations,
            degrade_reasons,
            guarded,
            resume_state,
            created_at: "now".to_string(),
        });
    }
}

impl Default for ConversationManager {
    fn default() -> Self {
        Self::new()
    }
}
