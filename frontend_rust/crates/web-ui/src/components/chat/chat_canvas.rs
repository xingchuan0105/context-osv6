use crate::reducer::{ChatTurnState, TurnStatus, reduce_chat_event};
use crate::session::{ConversationManager, ConversationMessage, MessageRole};
use contracts::chat::{ChatEvent, ChatRequest, TurnAttachment};
use contracts::workspaces::ChatSession;
use web_sdk::{
    Cancellation, TransportError, capabilities_to_wire, derive_agent_type_label,
    normalize_capabilities,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StreamScope {
    turn_generation: u64,
    conversation_epoch: u64,
}

pub struct PreparedUserTurn {
    pub request: ChatRequest,
    pub stream_scope: StreamScope,
    pub cancellation: Cancellation,
}

pub struct ChatCanvasModel {
    manager: ConversationManager,
    live_turn: ChatTurnState,
    cancellation: Option<Cancellation>,
    next_turn_generation: u64,
    active_stream_scope: Option<StreamScope>,
    retry_attachments: Vec<TurnAttachment>,
}

impl ChatCanvasModel {
    pub fn new() -> Self {
        Self {
            manager: ConversationManager::new(),
            live_turn: ChatTurnState::default(),
            cancellation: None,
            next_turn_generation: 0,
            active_stream_scope: None,
            retry_attachments: Vec::new(),
        }
    }

    pub fn manager(&self) -> &ConversationManager {
        &self.manager
    }

    pub fn live_turn(&self) -> &ChatTurnState {
        &self.live_turn
    }

    pub fn is_streaming(&self) -> bool {
        matches!(self.live_turn.status, TurnStatus::Streaming)
    }

    /// 用户发起提问
    pub fn prepare_user_turn(&mut self, query: &str) -> PreparedUserTurn {
        self.prepare_user_turn_with(query, &[])
    }

    /// 带当前能力标签发问。空切片保持 `agent_type=chat` / `capabilities=[]`。
    pub fn prepare_user_turn_with(
        &mut self,
        query: &str,
        capabilities: &[String],
    ) -> PreparedUserTurn {
        self.prepare_user_turn_with_attachments(query, capabilities, Vec::new())
    }

    pub fn prepare_user_turn_with_attachments(
        &mut self,
        query: &str,
        capabilities: &[String],
        attachments: Vec<TurnAttachment>,
    ) -> PreparedUserTurn {
        self.invalidate_active_stream();
        self.manager.append_user_message(query);
        self.manager.active.messages.last_mut().expect("user message").attachment_names =
            attachments.iter().map(|file| file.filename.clone()).collect();
        self.retry_attachments = attachments.clone();
        self.live_turn = ChatTurnState {
            request_id: None, // 等待服务端 Start 事件确立权威 request_id
            session_id: self.manager.active.session_id.clone(),
            status: TurnStatus::Streaming,
            ..Default::default()
        };
        self.next_turn_generation += 1;
        let stream_scope = StreamScope {
            turn_generation: self.next_turn_generation,
            conversation_epoch: self.manager.conversation_epoch,
        };
        let cancellation = Cancellation::new();
        self.cancellation = Some(cancellation.clone());
        self.active_stream_scope = Some(stream_scope);
        let caps = normalize_capabilities(capabilities.iter().map(String::as_str));

        PreparedUserTurn {
            request: ChatRequest {
                query: query.to_string(),
                workspace_id: self.manager.active.workspace_id.clone(),
                session_id: self.manager.active.session_id.clone(),
                agent_type: derive_agent_type_label(&caps).to_string(),
                capabilities: Some(capabilities_to_wire(&caps)),
                client_context: None,
                client_ip: None,
                source_type: None,
                source_token: None,
                doc_scope: vec![],
                messages: vec![],
                stream: true,
                debug: false,
                language: None,
                format_hint: None,
                attachments,
                turnstile_token: None,
            },
            stream_scope,
            cancellation,
        }
    }

    /// 接收流式事件并更新
    pub fn on_event(&mut self, stream_scope: StreamScope, event: ChatEvent) -> bool {
        // 本地流身份必须先于服务端 request_id 校验。旧流的迟到 Start 也不能
        // 抢先绑定到新 turn，更不能先污染共享 live_turn 再补做会话检查。
        if self.active_stream_scope != Some(stream_scope)
            || stream_scope.conversation_epoch != self.manager.conversation_epoch
        {
            return false;
        }

        let prev_status = self.live_turn.status.clone();
        if !reduce_chat_event(&mut self.live_turn, event) {
            return false;
        }

        if matches!(
            self.live_turn.status,
            TurnStatus::Streaming | TurnStatus::Done
        ) {
            if let Some(sid) = &self.live_turn.session_id {
                if self.manager.active.session_id.as_deref() != Some(sid) {
                    self.manager.active.session_id = Some(sid.clone());
                }
            }
        }

        if prev_status != TurnStatus::Done && self.live_turn.status == TurnStatus::Done {
            let answer = self.live_turn.answer_text.clone();
            let answer_blocks = self.live_turn.answer_blocks.clone();
            let reasoning = if self.live_turn.reasoning_summary.is_empty() {
                None
            } else {
                Some(self.live_turn.reasoning_summary.as_str())
            };
            let citations = self.live_turn.citations.clone();
            let tool_results = self.live_turn.tool_results.clone();
            let degrade_reasons = self.live_turn.degrade_reasons.clone();
            let guarded = self.live_turn.guarded;
            let message_id = self.live_turn.message_id;
            let activities = self.live_turn.activities.clone();
            let resume_state = self.live_turn.resume_state.clone();
            self.manager.append_assistant_message(
                &answer,
                answer_blocks,
                reasoning,
                activities,
                citations,
                tool_results,
                degrade_reasons,
                guarded,
                message_id,
                resume_state,
            );
        }

        if self.live_turn.status.is_terminal() {
            self.cancellation = None;
            self.active_stream_scope = None;
        }

        true
    }

    /// Done 落定后由页面回填本轮耗时（秒）：计时器在视图层，模型只负责落库。
    pub fn stamp_thinking_secs(&mut self, secs: u32) {
        if let Some(last) = self.manager.active.messages.last_mut() {
            if last.role == MessageRole::Assistant {
                last.thinking_secs = Some(secs);
            }
        }
    }

    /// 用户主动点击停止
    pub fn cancel(&mut self) -> bool {
        if !matches!(self.live_turn.status, TurnStatus::Streaming) {
            return false;
        }

        if let Some(cancel) = self.cancellation.take() {
            cancel.cancel();
        }
        self.active_stream_scope = None;
        self.live_turn.status = TurnStatus::Cancelled;
        true
    }

    pub fn new_personal_chat(&mut self, model_role: Option<&str>) {
        self.retry_attachments.clear();
        self.invalidate_active_stream();
        self.manager.new_personal_chat(model_role);
    }

    pub fn switch_to_personal_session(&mut self, session_id: &str) {
        self.retry_attachments.clear();
        self.invalidate_active_stream();
        self.manager.switch_to_personal_session(session_id);
    }

    pub fn switch_to_session(&mut self, session: &ChatSession) {
        self.retry_attachments.clear();
        self.invalidate_active_stream();
        self.manager.switch_to_session(session);
    }

    pub fn replace_session_list(&mut self, mut sessions: Vec<ChatSession>) {
        sessions.sort_by(|left, right| {
            right
                .updated_at
                .cmp(&left.updated_at)
                .then_with(|| left.id.cmp(&right.id))
        });
        self.manager.session_list = sessions;
    }

    /// 把只读历史写进当前会话。epoch / session 不匹配或正在流式时拒绝，
    /// 避免迟到响应覆盖新会话或打断当前 turn。
    pub fn apply_history(
        &mut self,
        session_id: &str,
        epoch: u64,
        session: Option<ChatSession>,
        messages: Vec<ConversationMessage>,
    ) -> bool {
        if self.manager.conversation_epoch != epoch {
            return false;
        }
        if self.manager.active.session_id.as_deref() != Some(session_id) {
            return false;
        }
        if self.is_streaming() {
            return false;
        }
        if let Some(session) = session {
            if session.id != session_id {
                return false;
            }
            self.manager.active.workspace_id = session.workspace_id;
            self.manager.active.model_role = session.model_role;
            self.manager.active.scope_kind = session.scope_kind;
        }
        self.manager.active.messages = messages;
        true
    }

    pub fn switch_to_workspace(&mut self, workspace_id: &str, session_id: Option<&str>) {
        self.retry_attachments.clear();
        self.invalidate_active_stream();
        self.manager.switch_to_workspace(workspace_id, session_id);
    }

    /// 重试上一轮提问
    pub fn retry_last(&mut self) -> Option<PreparedUserTurn> {
        self.retry_last_with(&[])
    }

    /// 重试时用当前芯片，不冻结上一轮 capabilities。
    pub fn retry_last_with(&mut self, capabilities: &[String]) -> Option<PreparedUserTurn> {
        if !self.has_retry_context() { return None; }
        let last_user_query = self
            .manager
            .active
            .messages
            .iter()
            .rfind(|m| m.role == MessageRole::User)
            .map(|m| m.content.clone())?;

        // 移除末尾残留回复
        while let Some(last) = self.manager.active.messages.last() {
            if last.role == MessageRole::Assistant {
                self.manager.active.messages.pop();
            } else {
                break;
            }
        }
        // 弹出上一条 User 提问，避免 prepare_user_turn 重复追加
        if let Some(last) = self.manager.active.messages.last() {
            if last.role == MessageRole::User && last.content == last_user_query {
                self.manager.active.messages.pop();
            }
        }

        Some(self.prepare_user_turn_with_attachments(&last_user_query, capabilities, self.retry_attachments.clone()))
    }

    pub fn has_retry_context(&self) -> bool {
        self.manager.active.messages.iter().rfind(|m| m.role == MessageRole::User)
            .is_some_and(|m| m.attachment_names.is_empty() || !self.retry_attachments.is_empty())
    }

    /// 流式落终后回填服务端消息 id：编辑入口依赖持久化 `message_id`，而流协议
    /// 只回传助手消息 id，刚发送的用户消息在重载历史前没有 id。尾部对齐——
    /// 从末尾向前按 (role, content) 配对，失配即停；新一轮已开始（本地尾部有
    /// 未持久化消息）时首对即失配，安全空转。返回实际回填数。
    pub fn backfill_message_ids(
        &mut self,
        session_id: &str,
        epoch: u64,
        wire: &[contracts::chat::ChatMessage],
    ) -> usize {
        if self.manager.conversation_epoch != epoch
            || self.manager.active.session_id.as_deref() != Some(session_id)
        {
            return 0;
        }
        let mut filled = 0;
        for (local, remote) in self
            .manager
            .active
            .messages
            .iter_mut()
            .rev()
            .zip(wire.iter().rev())
        {
            let role = match remote.role.as_str() {
                "user" => MessageRole::User,
                "assistant" => MessageRole::Assistant,
                _ => break,
            };
            if role != local.role || remote.content != local.content {
                break;
            }
            if local.message_id.is_none() {
                local.message_id = Some(remote.id);
                filled += 1;
            }
        }
        filled
    }

    /// 编辑并重发：服务端截断成功后同步本地视图——从该持久化消息起全部丢弃。
    /// 返回实际丢弃条数；找不到目标消息（历史未加载/已截断）返回 None。
    pub fn truncate_history_from(&mut self, message_id: i64) -> Option<usize> {
        let pos = self
            .manager
            .active
            .messages
            .iter()
            .position(|m| m.message_id == Some(message_id))?;
        let dropped = self.manager.active.messages.len() - pos;
        self.manager.active.messages.truncate(pos);
        Some(dropped)
    }

    /// Transport 层失败（HTTP 非 2xx、断流、坏帧、取消）进入可恢复终态。
    /// 与 on_event 相同的 scope 校验：旧流的迟到失败不能改写新 turn；
    /// 已达终态的 turn 不被覆盖。
    pub fn on_transport_error(&mut self, stream_scope: StreamScope, error: TransportError) -> bool {
        if self.active_stream_scope != Some(stream_scope)
            || stream_scope.conversation_epoch != self.manager.conversation_epoch
        {
            return false;
        }
        if self.live_turn.status.is_terminal() {
            return false;
        }

        if matches!(error, TransportError::Cancelled) {
            self.live_turn.status = TurnStatus::Cancelled;
        } else {
            self.live_turn.status = TurnStatus::Error {
                code: transport_error_code(&error).to_string(),
                message: error.to_string(),
            };
        }
        self.cancellation = None;
        self.active_stream_scope = None;
        true
    }

    /// 流读到 EOF 但没有 Done/Error 收尾（断网、代理截断、后端提前关连接）：
    /// 把仍停在非终态的 turn 收束为 Error，避免永转与 scope 泄漏。
    /// 已画出的部分答案保留在 live bubble 内，用户可读并可走重试。
    pub fn on_stream_ended(&mut self, stream_scope: StreamScope) -> bool {
        if self.active_stream_scope != Some(stream_scope)
            || stream_scope.conversation_epoch != self.manager.conversation_epoch
        {
            return false;
        }
        if self.live_turn.status.is_terminal() {
            return false;
        }
        self.live_turn.status = TurnStatus::Error {
            code: "interrupted".to_string(),
            message: "stream ended without a terminal event".to_string(),
        };
        self.cancellation = None;
        self.active_stream_scope = None;
        true
    }

    fn invalidate_active_stream(&mut self) {
        if let Some(cancel) = self.cancellation.take() {
            cancel.cancel();
        }
        self.active_stream_scope = None;
        self.live_turn = ChatTurnState::default();
    }
}

impl Default for ChatCanvasModel {
    fn default() -> Self {
        Self::new()
    }
}

fn transport_error_code(error: &TransportError) -> &'static str {
    match error {
        TransportError::Network(_) => "network",
        TransportError::Unauthorized => "unauthorized",
        TransportError::Forbidden(_) => "forbidden",
        TransportError::PaymentRequired(_) => "payment_required",
        TransportError::RateLimited => "rate_limited",
        TransportError::HttpStatus { .. } => "http_status",
        TransportError::EmptyBody => "empty_body",
        TransportError::Interrupted(_) => "interrupted",
        TransportError::HeartbeatTimeout => "heartbeat_timeout",
        TransportError::Framing(_) => "framing",
        TransportError::Serialization(_) => "serialization",
        TransportError::Cancelled => "cancelled",
        TransportError::Unavailable(_) => "unavailable",
        TransportError::Server(_) => "server",
    }
}
