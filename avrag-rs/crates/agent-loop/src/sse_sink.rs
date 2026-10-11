//! SSE sink: bridges `AgentEvent` into the existing `ChatEvent` SSE transport.
//!
//! `SseSink` receives agent-level events and maps them to the frontend-facing `ChatEvent`
//! variants so that the handler can reuse `sse_response_from_receiver` without change.

use crate::events::{AgentEvent, AgentEventSink};
use contracts::chat::ChatEvent;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc::Sender;

/// Sink that maps `AgentEvent` to `ChatEvent` and forwards them into the
/// SSE channel used by the HTTP handlers.
///
/// The channel is bounded: when the client socket drains slowly, `emit`
/// awaits capacity — backpressure propagates into the agent loop instead of
/// piling events into memory.
pub struct SseSink {
    sender: Sender<ChatEvent>,
    request_id: String,
    session_id: String,
    message_id: i64,
    agent_type: String,
    emit_done: bool,
    emit_debug_trace: bool,
    answer_started: AtomicBool,
    message_delta_emitted: AtomicBool,
    citations_emitted: AtomicBool,
    /// Shared log of progress-relevant events (Activity + Reasoning) for persistence.
    progress_events: Arc<Mutex<Vec<AgentEvent>>>,
}

impl Clone for SseSink {
    fn clone(&self) -> Self {
        Self {
            sender: self.sender.clone(),
            request_id: self.request_id.clone(),
            session_id: self.session_id.clone(),
            message_id: self.message_id,
            agent_type: self.agent_type.clone(),
            emit_done: self.emit_done,
            emit_debug_trace: self.emit_debug_trace,
            answer_started: AtomicBool::new(self.answer_started.load(Ordering::SeqCst)),
            message_delta_emitted: AtomicBool::new(
                self.message_delta_emitted.load(Ordering::SeqCst),
            ),
            citations_emitted: AtomicBool::new(self.citations_emitted.load(Ordering::SeqCst)),
            progress_events: self.progress_events.clone(),
        }
    }
}

impl SseSink {
    pub fn new(
        sender: Sender<ChatEvent>,
        request_id: String,
        session_id: String,
        message_id: i64,
    ) -> Self {
        Self::new_with_agent_type(
            sender,
            request_id,
            session_id,
            message_id,
            "chat".to_string(),
        )
    }

    pub fn new_with_agent_type(
        sender: Sender<ChatEvent>,
        request_id: String,
        session_id: String,
        message_id: i64,
        agent_type: String,
    ) -> Self {
        Self {
            sender,
            request_id,
            session_id,
            message_id,
            agent_type,
            emit_done: true,
            emit_debug_trace: false,
            answer_started: AtomicBool::new(false),
            message_delta_emitted: AtomicBool::new(false),
            citations_emitted: AtomicBool::new(false),
            progress_events: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub fn without_done_event(mut self) -> Self {
        self.emit_done = false;
        self
    }

    pub fn with_debug_trace(mut self, enabled: bool) -> Self {
        self.emit_debug_trace = enabled;
        self
    }

    pub fn has_message_delta(&self) -> bool {
        self.message_delta_emitted.load(Ordering::SeqCst)
    }

    pub fn has_citations_emitted(&self) -> bool {
        self.citations_emitted.load(Ordering::SeqCst)
    }

    /// Progress snapshot for assistant `turn_metadata` (None when nothing to show).
    pub fn progress_turn_metadata(&self) -> Option<serde_json::Value> {
        let events = self
            .progress_events
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default();
        crate::progress::assistant_progress_turn_metadata(&self.agent_type, &events)
    }

    fn record_progress_event(&self, event: &AgentEvent) {
        // Evaluation rides along only so its `signals.resume_state` can be
        // projected into turn_metadata — the snapshot builder ignores every
        // other field on it.
        if !matches!(
            event,
            AgentEvent::Activity { .. }
                | AgentEvent::ReasoningSummaryDelta { .. }
                | AgentEvent::Evaluation { .. }
        ) {
            return;
        }
        if let Ok(mut guard) = self.progress_events.lock() {
            guard.push(event.clone());
        }
    }

    /// Send a single `AgentEvent` after mapping it to `ChatEvent`.
    pub fn send(&self, event: AgentEvent) {
        if matches!(event, AgentEvent::Done { .. }) && !self.emit_done {
            return;
        }
        if matches!(event, AgentEvent::DebugTrace { .. }) && !self.emit_debug_trace {
            return;
        }
        // Audit records are internal — never forwarded to the client SSE stream.
        if matches!(event, AgentEvent::Audit { .. }) {
            return;
        }
        self.record_progress_event(&event);
        if matches!(&event, AgentEvent::Citations { citations } if !citations.is_empty()) {
            self.citations_emitted.store(true, Ordering::SeqCst);
        }
        let chat_event = self.map_event(event);
        // Sync callers (tests) only — the production path is async `emit`.
        // A full bounded channel here drops with a warning rather than blocking
        // a sync context.
        if let Err(tokio::sync::mpsc::error::TrySendError::Full(_)) =
            self.sender.try_send(chat_event)
        {
            tracing::warn!(request_id = %self.request_id, "sse sink channel full in sync send; event dropped");
        }
    }

    /// Async variant used by `emit`: awaits channel capacity so a slow client
    /// applies backpressure to the agent loop instead of growing memory.
    async fn send_async(&self, event: AgentEvent) {
        if matches!(event, AgentEvent::Done { .. }) && !self.emit_done {
            return;
        }
        if matches!(event, AgentEvent::DebugTrace { .. }) && !self.emit_debug_trace {
            return;
        }
        if matches!(event, AgentEvent::Audit { .. }) {
            return;
        }
        self.record_progress_event(&event);
        if matches!(&event, AgentEvent::Citations { citations } if !citations.is_empty()) {
            self.citations_emitted.store(true, Ordering::SeqCst);
        }
        let chat_event = self.map_event(event);
        // Client disconnected (receiver dropped) → send fails; nothing to do.
        let _ = self.sender.send(chat_event).await;
    }

    fn map_event(&self, event: AgentEvent) -> ChatEvent {
        match event {
            AgentEvent::Activity {
                stage,
                message,
                detail,
                counts,
                sources_preview,
            } => ChatEvent::Activity {
                request_id: self.request_id.clone(),
                phase: stage,
                title: message,
                detail,
                counts,
                sources_preview,
                timestamp: Some(now_rfc3339()),
            },
            AgentEvent::ReasoningSummaryDelta { text } => ChatEvent::ReasoningSummaryDelta {
                request_id: self.request_id.clone(),
                message_id: self.message_id,
                content: text,
            },
            AgentEvent::MessageDelta { text } => ChatEvent::Token {
                request_id: self.request_id.clone(),
                message_id: self.message_id,
                content: text,
            },
            AgentEvent::Citations { citations } => ChatEvent::Citations {
                request_id: self.request_id.clone(),
                message_id: self.message_id,
                citations: citations
                    .into_iter()
                    .filter_map(|c| serde_json::to_value(c).ok())
                    .collect(),
            },
            AgentEvent::Usage {
                provider,
                model,
                prompt_tokens,
                completion_tokens,
                total_tokens,
                request_count,
                metadata,
            } => ChatEvent::Trace {
                request_id: self.request_id.clone(),
                stage: "usage".to_string(),
                status: "ok".to_string(),
                detail: Some(serde_json::json!({
                    "provider": provider,
                    "model": model,
                    "prompt_tokens": prompt_tokens,
                    "completion_tokens": completion_tokens,
                    "total_tokens": total_tokens,
                    "request_count": request_count,
                    "metadata": metadata,
                })),
            },
            AgentEvent::Done {
                final_message,
                usage,
            } => {
                let answer = final_message.clone().unwrap_or_default();
                ChatEvent::Done {
                    request_id: self.request_id.clone(),
                    session_id: self.session_id.clone(),
                    message_id: self.message_id,
                    payload: serde_json::json!({
                        "session_id": self.session_id,
                        "message_id": self.message_id,
                        "agent_type": self.agent_type,
                        "answer": answer,
                        "final_message": final_message,
                        "usage": usage,
                    }),
                }
            }
            AgentEvent::Error { code, message } => ChatEvent::Error {
                request_id: self.request_id.clone(),
                code,
                message,
            },
            AgentEvent::DebugTrace { kind, payload } => ChatEvent::Trace {
                request_id: self.request_id.clone(),
                stage: kind,
                status: "debug".to_string(),
                detail: Some(payload),
            },
            AgentEvent::PlanDecision {
                selected_tools,
                selected_skills,
                selected_writing_styles,
                behavior_mode,
                reasoning,
            } => ChatEvent::Trace {
                request_id: self.request_id.clone(),
                stage: "plan_decision".to_string(),
                status: "ok".to_string(),
                detail: Some(serde_json::json!({
                    "selected_tools": selected_tools,
                    "selected_skills": selected_skills,
                    "selected_writing_styles": selected_writing_styles,
                    "behavior_mode": behavior_mode,
                    "reasoning": reasoning,
                })),
            },
            AgentEvent::ToolCall { tool, args } => ChatEvent::Trace {
                request_id: self.request_id.clone(),
                stage: format!("tool_call.{}", tool),
                status: "ok".to_string(),
                detail: Some(serde_json::json!({
                    "tool": tool,
                    "args": args,
                })),
            },
            AgentEvent::ToolResult {
                tool,
                status,
                data,
                elapsed_ms,
            } => ChatEvent::Trace {
                request_id: self.request_id.clone(),
                stage: format!("tool_result.{}", tool),
                status: format!("{:?}", status).to_lowercase(),
                detail: Some(serde_json::json!({
                    "tool": tool,
                    "status": status,
                    "data": data,
                    "elapsed_ms": elapsed_ms,
                })),
            },
            AgentEvent::Evaluation {
                signals,
                decision,
                reasoning,
            } => ChatEvent::Trace {
                request_id: self.request_id.clone(),
                stage: "evaluation".to_string(),
                status: "ok".to_string(),
                detail: Some(serde_json::json!({
                    "signals": signals,
                    "decision": decision,
                    "reasoning": reasoning,
                })),
            },
            AgentEvent::BudgetTick { current, max } => ChatEvent::Trace {
                request_id: self.request_id.clone(),
                stage: "budget_tick".to_string(),
                status: "ok".to_string(),
                detail: Some(serde_json::json!({
                    "current": current,
                    "max": max,
                })),
            },
            AgentEvent::Audit { .. } => {
                unreachable!("Audit events are filtered in on_event before map_event")
            }
            AgentEvent::RoutingDecision {
                mode_id,
                matched_rule,
                confidence,
                explanation,
            } => ChatEvent::Trace {
                request_id: self.request_id.clone(),
                stage: "routing_decision".to_string(),
                status: "ok".to_string(),
                detail: Some(serde_json::json!({
                    "mode_id": mode_id,
                    "matched_rule": matched_rule,
                    "confidence": confidence,
                    "explanation": explanation,
                })),
            },
            AgentEvent::Terminal { decision, reason } => ChatEvent::Trace {
                request_id: self.request_id.clone(),
                stage: "terminal".to_string(),
                status: "ok".to_string(),
                detail: Some(serde_json::json!({
                    "decision": decision,
                    "reason": reason,
                })),
            },
            AgentEvent::TraceSummary {
                trace_id,
                total_elapsed_ms,
            } => ChatEvent::Trace {
                request_id: self.request_id.clone(),
                stage: "trace_summary".to_string(),
                status: "ok".to_string(),
                detail: Some(serde_json::json!({
                    "trace_id": trace_id,
                    "total_elapsed_ms": total_elapsed_ms,
                })),
            },
            AgentEvent::TurnStart { iteration, phase } => ChatEvent::Trace {
                request_id: self.request_id.clone(),
                stage: "turn_start".to_string(),
                status: "ok".to_string(),
                detail: Some(serde_json::json!({
                    "iteration": iteration,
                    "phase": phase,
                })),
            },
            AgentEvent::TurnEnd {
                iteration,
                exit_reason,
            } => ChatEvent::Trace {
                request_id: self.request_id.clone(),
                stage: "turn_end".to_string(),
                status: "ok".to_string(),
                detail: Some(serde_json::json!({
                    "iteration": iteration,
                    "exit_reason": exit_reason,
                })),
            },
            AgentEvent::SynthesisContract { schema_version } => ChatEvent::Activity {
                request_id: self.request_id.clone(),
                phase: "synthesis_contract".to_string(),
                title: format!("Synthesis contract: {schema_version}"),
                detail: None,
                counts: BTreeMap::new(),
                sources_preview: Vec::new(),
                timestamp: Some(now_rfc3339()),
            },
        }
    }

    async fn ensure_answer_started(&self) -> Result<(), ()> {
        if self
            .answer_started
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
        {
            self.sender
                .send(ChatEvent::AnswerStart {
                    request_id: self.request_id.clone(),
                    session_id: self.session_id.clone(),
                    message_id: self.message_id,
                    agent_type: self.agent_type.clone(),
                })
                .await
                .map_err(|_| ())?;
        }
        Ok(())
    }
}

#[async_trait::async_trait]
impl AgentEventSink for SseSink {
    async fn emit(&self, event: AgentEvent) -> Result<(), ()> {
        if matches!(event, AgentEvent::MessageDelta { .. }) {
            self.ensure_answer_started().await?;
            self.message_delta_emitted.store(true, Ordering::SeqCst);
        }
        self.send_async(event).await;
        Ok(())
    }

    fn clone_boxed(&self) -> Box<dyn AgentEventSink> {
        Box::new(self.clone())
    }
}

fn now_rfc3339() -> String {
    chrono::Utc::now().to_rfc3339()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::events::{AgentEvent, AgentEventSink};
    use contracts::chat::Citation;
    use tokio::sync::mpsc::channel;

    #[test]
    fn test_sse_sink_maps_activity() {
        let (tx, mut rx) = channel::<ChatEvent>(1024);
        let sink = SseSink::new(tx, "req-1".to_string(), "sess-1".to_string(), 42);
        sink.send(AgentEvent::Activity {
            stage: "planning".to_string(),
            message: " analysing".to_string(),
            detail: None,
            counts: Default::default(),
            sources_preview: Vec::new(),
        });
        let event = rx.try_recv().expect("activity event should be sent");
        assert!(
            matches!(event, ChatEvent::Activity { request_id, phase, title, .. }
                if request_id == "req-1" && phase == "planning" && title == " analysing"
            )
        );
    }

    #[test]
    fn test_sse_sink_maps_message_delta() {
        let (tx, mut rx) = channel::<ChatEvent>(1024);
        let sink = SseSink::new(tx, "req-1".to_string(), "sess-1".to_string(), 7);
        sink.send(AgentEvent::MessageDelta {
            text: "hello".to_string(),
        });
        let event = rx.try_recv().expect("token event should be sent");
        assert!(
            matches!(event, ChatEvent::Token { request_id, message_id, content }
                if request_id == "req-1" && message_id == 7 && content == "hello"
            )
        );
    }

    #[tokio::test]
    async fn test_sse_sink_is_agent_event_sink_and_starts_answer_before_first_delta() {
        let (tx, mut rx) = channel::<ChatEvent>(1024);
        let sink = SseSink::new(tx, "req-1".to_string(), "sess-1".to_string(), 7);
        assert!(!sink.has_message_delta());

        sink.emit(AgentEvent::MessageDelta {
            text: "hello".to_string(),
        })
        .await;
        assert!(sink.has_message_delta());

        let first = rx
            .try_recv()
            .expect("answer_start should be sent before first delta");
        assert!(
            matches!(first, ChatEvent::AnswerStart { request_id, session_id, message_id, agent_type }
                if request_id == "req-1" && session_id == "sess-1" && message_id == 7 && agent_type == "chat"
            )
        );

        let second = rx
            .try_recv()
            .expect("token event should follow answer_start");
        assert!(
            matches!(second, ChatEvent::Token { request_id, message_id, content }
                if request_id == "req-1" && message_id == 7 && content == "hello"
            )
        );
    }

    #[test]
    fn test_sse_sink_maps_citations() {
        let (tx, mut rx) = channel::<ChatEvent>(1024);
        let sink = SseSink::new(tx, "req-1".to_string(), "sess-1".to_string(), 1);
        sink.send(AgentEvent::Citations {
            citations: vec![Citation {
                citation_id: 1,
                source_scope: None,
                citation_status: None,
                doc_id: "d1".to_string(),
                chunk_id: None,
                page: None,
                doc_name: "doc".to_string(),
                preview: None,
                content: None,
                score: 1.0,
                layer: None,
                chunk_type: None,
                asset_id: None,
                caption: None,
                image_url: None,
                parser_backend: None,
                source_locator: None,
                parse_run_id: None,
            }],
        });
        let event = rx.try_recv().expect("citations event should be sent");
        assert!(
            matches!(event, ChatEvent::Citations { request_id, message_id, .. }
                if request_id == "req-1" && message_id == 1
            )
        );
    }

    #[test]
    fn test_sse_sink_maps_error() {
        let (tx, mut rx) = channel::<ChatEvent>(1024);
        let sink = SseSink::new(tx, "req-1".to_string(), "sess-1".to_string(), 0);
        sink.send(AgentEvent::Error {
            code: "E404".to_string(),
            message: "not found".to_string(),
        });
        let event = rx.try_recv().expect("error event should be sent");
        assert!(
            matches!(event, ChatEvent::Error { request_id, code, message }
                if request_id == "req-1" && code == "E404" && message == "not found"
            )
        );
    }

    #[test]
    fn test_sse_sink_maps_done() {
        let (tx, mut rx) = channel::<ChatEvent>(1024);
        let sink = SseSink::new(tx, "req-1".to_string(), "sess-1".to_string(), 99);
        sink.send(AgentEvent::Done {
            final_message: Some("done".to_string()),
            usage: None,
        });
        let event = rx.try_recv().expect("done event should be sent");
        assert!(
            matches!(&event, ChatEvent::Done { request_id, session_id, message_id, .. }
                if request_id == "req-1" && session_id == "sess-1" && *message_id == 99
            )
        );
        let ChatEvent::Done { payload, .. } = event else {
            unreachable!();
        };
        assert_eq!(
            payload.get("agent_type").and_then(|value| value.as_str()),
            Some("chat")
        );
        assert_eq!(
            payload.get("answer").and_then(|value| value.as_str()),
            Some("done")
        );
        assert_eq!(
            payload
                .get("final_message")
                .and_then(|value| value.as_str()),
            Some("done")
        );
    }

    #[test]
    fn test_sse_sink_suppresses_debug_trace_by_default() {
        let (tx, mut rx) = channel::<ChatEvent>(1024);
        let sink = SseSink::new(tx, "req-1".to_string(), "sess-1".to_string(), 0);
        sink.send(AgentEvent::DebugTrace {
            kind: "search.execution".to_string(),
            payload: serde_json::json!({"internal": true}),
        });
        assert!(rx.try_recv().is_err());
    }

    #[test]
    fn test_sse_sink_maps_debug_trace_when_enabled() {
        let (tx, mut rx) = channel::<ChatEvent>(1024);
        let sink =
            SseSink::new(tx, "req-1".to_string(), "sess-1".to_string(), 0).with_debug_trace(true);
        sink.send(AgentEvent::DebugTrace {
            kind: "search.execution".to_string(),
            payload: serde_json::json!({"internal": true}),
        });
        let event = rx
            .try_recv()
            .expect("debug trace event should be sent when enabled");
        assert!(matches!(event, ChatEvent::Trace { stage, status, .. }
            if stage == "search.execution" && status == "debug"));
    }

    #[test]
    fn test_sse_sink_tracks_citations_emitted() {
        let (tx, mut rx) = channel::<ChatEvent>(1024);
        let sink = SseSink::new(tx, "req-1".to_string(), "sess-1".to_string(), 1);
        assert!(!sink.has_citations_emitted());

        sink.send(AgentEvent::Citations {
            citations: vec![Citation {
                citation_id: 1,
                source_scope: None,
                citation_status: None,
                doc_id: "d1".to_string(),
                chunk_id: Some("chunk-a".to_string()),
                page: None,
                doc_name: "doc".to_string(),
                preview: None,
                content: None,
                score: 1.0,
                layer: None,
                chunk_type: None,
                asset_id: None,
                caption: None,
                image_url: None,
                parser_backend: None,
                source_locator: None,
                parse_run_id: None,
            }],
        });
        assert!(sink.has_citations_emitted());
        let _ = rx.try_recv().expect("citations event should be sent");

        sink.send(AgentEvent::Citations { citations: vec![] });
        assert!(
            sink.has_citations_emitted(),
            "empty citations must not clear flag"
        );
    }

    #[test]
    fn test_sse_sink_can_suppress_done() {
        let (tx, mut rx) = channel::<ChatEvent>(1024);
        let sink =
            SseSink::new(tx, "req-1".to_string(), "sess-1".to_string(), 99).without_done_event();
        sink.send(AgentEvent::Done {
            final_message: Some("done".to_string()),
            usage: None,
        });
        assert!(rx.try_recv().is_err());
    }
}
