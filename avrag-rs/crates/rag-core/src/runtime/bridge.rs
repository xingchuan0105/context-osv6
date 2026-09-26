//! Sandbox retrieval bridge — maps Python shim RPC to `RagRuntime` tool dispatch.

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use avrag_code_interpreter::HostBridge;
use contracts::auth_runtime::AuthContext;
use contracts::{ToolCall, ToolResult, ToolStatus};
use serde_json::{Value, json};
use tracing::info;

use super::tools;
use crate::RagRuntime;

/// One sandbox `client.*` call with product-progress metadata (not for UI raw tool dump).
#[derive(Debug, Clone)]
pub struct CapturedBridgeCall {
    /// SDK method name (registry canonical id, e.g. `dense`).
    pub method: String,
    /// Human query / terms from call args when present.
    pub query: Option<String>,
    pub result: ToolResult,
}

/// Host-side bridge backed by `RagRuntime` tool dispatch.
pub struct RuntimeBridge {
    runtime: Arc<RagRuntime>,
    auth: AuthContext,
    doc_scope: Vec<String>,
    captured_results: Arc<Mutex<Vec<ToolResult>>>,
    captured_calls: Arc<Mutex<Vec<CapturedBridgeCall>>>,
    /// K2: retrieval-log alias counter (`#1 #2 …`), shared across all blocks
    /// of one worker run (per-worker namespace; agent-loop IterationState
    /// owns the Arc). Tests default to a fresh counter.
    alias_counter: Arc<std::sync::atomic::AtomicU64>,
    /// Cross-round `chunk_id → first alias` for reseen closure (any member of
    /// an S+L run maps to the same alias). Shared across the run.
    seen_chunk_aliases: Arc<Mutex<std::collections::HashMap<String, String>>>,
    /// Durable full body text keyed by chunk_id (for card/expand plan).
    seen_chunk_bodies: Arc<Mutex<std::collections::HashMap<String, String>>>,
    /// Optional evidence knockout (e.g. agent-loop `KnockoutState`).
    /// Runs after alias/visibility; strips suppressed chunks before Python print.
    knockout_apply: Option<Arc<dyn Fn(&mut Value) + Send + Sync>>,
    /// Evidence ledger (ADR-0012 §3.5): run-scoped, shared across the worker
    /// run's codegen blocks like `seen_chunk_aliases`.
    evidence: Arc<Mutex<super::evidence::EvidenceLedger>>,
    /// Literal probe patterns that already returned 0 hits in this run (M3):
    /// an identical resubmission is refused host-side instead of burning
    /// another round on a known-dead probe.
    zero_hit_queries: Arc<Mutex<std::collections::HashSet<String>>>,
}

impl RuntimeBridge {
    pub fn new(runtime: Arc<RagRuntime>, auth: AuthContext, doc_scope: Vec<String>) -> Self {
        Self {
            runtime,
            auth,
            doc_scope,
            captured_results: Arc::new(Mutex::new(Vec::new())),
            captured_calls: Arc::new(Mutex::new(Vec::new())),
            alias_counter: Arc::new(std::sync::atomic::AtomicU64::new(0)),
            seen_chunk_aliases: Arc::new(Mutex::new(std::collections::HashMap::new())),
            seen_chunk_bodies: Arc::new(Mutex::new(std::collections::HashMap::new())),
            knockout_apply: None,
            evidence: Arc::new(Mutex::new(super::evidence::EvidenceLedger::default())),
            zero_hit_queries: Arc::new(Mutex::new(std::collections::HashSet::new())),
        }
    }

    /// Share the run's zero-hit probe set across codegen blocks
    /// (agent-loop `EvidencePool` owns the Arc).
    pub fn with_zero_hit_queries(
        mut self,
        set: Arc<Mutex<std::collections::HashSet<String>>>,
    ) -> Self {
        self.zero_hit_queries = set;
        self
    }

    /// Share the run's evidence ledger across codegen blocks (agent-loop
    /// `EvidencePool` owns the Arc).
    pub fn with_evidence_ledger(
        mut self,
        ledger: Arc<Mutex<super::evidence::EvidenceLedger>>,
    ) -> Self {
        self.evidence = ledger;
        self
    }

    /// K2: share one alias counter across the worker run's blocks.
    pub fn with_alias_counter(mut self, counter: Arc<std::sync::atomic::AtomicU64>) -> Self {
        self.alias_counter = counter;
        self
    }

    /// Share cross-round chunk→alias map for body dedupe / reseen closure.
    pub fn with_seen_chunk_aliases(
        mut self,
        map: Arc<Mutex<std::collections::HashMap<String, String>>>,
    ) -> Self {
        self.seen_chunk_aliases = map;
        self
    }

    /// Share durable body store (optional; default private map).
    pub fn with_seen_chunk_bodies(
        mut self,
        map: Arc<Mutex<std::collections::HashMap<String, String>>>,
    ) -> Self {
        self.seen_chunk_bodies = map;
        self
    }

    /// Install evidence knockout filter (runs after alias/visibility; used for SaC print path).
    pub fn with_knockout_apply(
        mut self,
        f: Arc<dyn Fn(&mut Value) + Send + Sync>,
    ) -> Self {
        self.knockout_apply = Some(f);
        self
    }

    /// Drain tool results recorded during sandbox bridge calls (for citation/degrade assembly).
    pub fn take_captured_results(&self) -> Vec<ToolResult> {
        self.captured_results
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .drain(..)
            .collect()
    }

    /// Drain per-call progress metadata (method + query + result).
    pub fn take_captured_calls(&self) -> Vec<CapturedBridgeCall> {
        self.captured_calls
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .drain(..)
            .collect()
    }

    fn extract_query(method: &str, args: &Value) -> Option<String> {
        match method {
            "web" | "route" => args
                .get("query")
                .and_then(|v| v.as_str())
                .map(str::to_owned),
            "facet" => args
                .get("axis")
                .and_then(|v| v.as_str())
                .zip(args.get("label").and_then(|v| v.as_str()))
                .map(|(a, l)| format!("{a}:{l}")),
            "fetch" => args.get("url").and_then(|v| v.as_str()).map(str::to_owned),
            _ => None,
        }
    }

    /// SaC retrieval methods implemented by this host (parity with shim minus
    /// base/web ports, which the composite host in agent-loop fills).
    ///
    /// Derived from the `contracts::sdk_primitives` registry RAG face (D10);
    /// full product surface: `avrag_code_interpreter::bridge_shim_client_method_names`.
    pub fn supported_method_names() -> &'static [&'static str] {
        use contracts::sdk_primitives::{SdkCapability, ids_for};
        static NAMES: std::sync::OnceLock<&'static [&'static str]> = std::sync::OnceLock::new();
        NAMES.get_or_init(|| {
            let ids = ids_for(SdkCapability::RAG);
            Box::leak(ids.into_boxed_slice())
        })
    }

    fn bridge_error(code: &str, message: impl Into<String>) -> Value {
        json!({
            "error": {
                "code": code,
                "message": message.into(),
            }
        })
    }

    /// Run-local ops (ledger/note/answer/stage_document) never reach
    /// `tools::dispatch`; record them into the capture surfaces directly so
    /// query-card required actions, bridge-call accounting, and degrade
    /// traces observe the call like a dispatched tool result.
    fn finish_local_op(&self, method: &str, args: &Value, data: Value) -> Value {
        let result = ToolResult {
            tool: method.to_string(),
            version: "1.0".to_string(),
            status: if data.get("error").is_some() {
                ToolStatus::Error
            } else {
                ToolStatus::Ok
            },
            data: Some(data.clone()),
            trace: None,
        };
        self.captured_results
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(result.clone());
        self.captured_calls
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(CapturedBridgeCall {
                method: method.to_string(),
                query: Self::extract_query(method, args),
                result,
            });
        data
    }

    /// Intersect caller-supplied doc ids against the bridge's session scope.
    /// Uses the single shared `intersect_doc_scope` (scoped_rag_dispatch): the
    /// LLM/codegen caller can never widen scope beyond what the session established.
    fn resolve_doc_ids(&self, caller: &[String]) -> Vec<String> {
        super::scoped_rag_dispatch::intersect_doc_scope(caller, &self.doc_scope)
    }

    fn method_to_tool_call(&self, method: &str, args: &Value) -> Result<ToolCall, Value> {
        match method {
            // grep: line-level locate + exact total_hits (A4: sole line primitive).
            // doc_ids intersect session scope (resolve_doc_ids).
            "grep" => {
                let doc_ids = self.resolve_doc_ids(&caller_string_array(args, "doc_ids"));
                if doc_ids.is_empty() {
                    return Err(Self::bridge_error(
                        "invalid_args",
                        "doc_ids is required when doc_scope is empty",
                    ));
                }
                let pattern = args
                    .get("pattern")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string();
                Ok(ToolCall {
                    tool: "doc_grep".to_string(),
                    version: "1.0".to_string(),
                    args: serde_json::to_value(contracts::DocGrepArgs {
                        pattern,
                        doc_ids,
                        regex: args.get("regex").and_then(|v| v.as_bool()).unwrap_or(false),
                        context: args.get("context").and_then(|v| v.as_u64()).unwrap_or(0) as u32,
                        max_hits: args
                            .get("max_hits")
                            .and_then(|v| v.as_u64())
                            .map(|v| v as u32),
                    })
                    .unwrap_or_default(),
                })
            }
            // route: query-side Jev judgement + soft-match over chunk_facet.
            // doc_ids intersect session scope (fail-closed, like grep).
            "route" => {
                let query = args
                    .get("query")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| Self::bridge_error("invalid_args", "query is required"))?;
                let doc_ids = self.resolve_doc_ids(&caller_string_array(args, "doc_ids"));
                if doc_ids.is_empty() {
                    return Err(Self::bridge_error(
                        "invalid_args",
                        "doc_ids is required when doc_scope is empty",
                    ));
                }
                Ok(ToolCall {
                    tool: "route".to_string(),
                    version: "1.0".to_string(),
                    args: serde_json::to_value(contracts::RouteArgs {
                        query: query.to_string(),
                        theta: args
                            .get("theta")
                            .and_then(|v| v.as_f64())
                            .unwrap_or(0.5),
                        limit: args
                            .get("limit")
                            .and_then(|v| v.as_u64())
                            .unwrap_or(50) as u32,
                        doc_ids,
                    })
                    .unwrap_or_default(),
                })
            }
            // facet: posting-list lookup, same scope enforcement.
            "facet" => {
                let axis = args
                    .get("axis")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| Self::bridge_error("invalid_args", "axis is required"))?;
                let label = args
                    .get("label")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| Self::bridge_error("invalid_args", "label is required"))?;
                let doc_ids = self.resolve_doc_ids(&caller_string_array(args, "doc_ids"));
                if doc_ids.is_empty() {
                    return Err(Self::bridge_error(
                        "invalid_args",
                        "doc_ids is required when doc_scope is empty",
                    ));
                }
                Ok(ToolCall {
                    tool: "facet".to_string(),
                    version: "1.0".to_string(),
                    args: serde_json::to_value(contracts::FacetArgs {
                        axis: axis.to_string(),
                        label: label.to_string(),
                        theta: args
                            .get("theta")
                            .and_then(|v| v.as_f64())
                            .unwrap_or(0.5),
                        limit: args.get("limit").and_then(|v| v.as_u64()).map(|v| v as u32),
                        doc_ids,
                    })
                    .unwrap_or_default(),
                })
            }
            // read: canonical-body window. Single doc_id — out-of-scope ids are
            // rejected when the session scope is enforced (same rule the bridge
            // applies to index_lookup/doc_read_lines).
            "read" => {
                let doc_id = args
                    .get("doc_id")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| Self::bridge_error("invalid_args", "doc_id is required"))?;
                if !self.doc_scope.is_empty() && !self.doc_scope.iter().any(|d| d == doc_id) {
                    return Err(Self::bridge_error(
                        "invalid_args",
                        "doc_id is outside the session scope",
                    ));
                }
                Ok(ToolCall {
                    tool: "doc_read".to_string(),
                    version: "1.0".to_string(),
                    args: serde_json::to_value(contracts::DocReadArgs {
                        doc_id: doc_id.to_string(),
                        offset: args.get("offset").and_then(|v| v.as_u64()).unwrap_or(0),
                        len: args.get("len").and_then(|v| v.as_u64()).unwrap_or(0),
                    })
                    .unwrap_or_default(),
                })
            }
            // Non-retrieval SaC ports are owned by the composite host (agent-loop).
            "web" | "fetch" | "history" | "user_profile" | "save" | "load"
            | "user_context" | "calculator" | "weather_query" => Err(Self::bridge_error(
                "not_configured",
                format!(
                    "{method} is a SaC SDK method but this RuntimeBridge has no web/memory/fs/tool port; \
                     use the product SacHostBridge"
                ),
            )),
            other => Err(Self::bridge_error(
                "unknown_method",
                format!("unsupported bridge method: {other}"),
            )),
        }
    }

    fn tool_result_to_bridge_data(result: &ToolResult) -> Value {
        if result.status != ToolStatus::Ok {
            let message = result
                .data
                .as_ref()
                .and_then(|d| d.get("error"))
                .and_then(|e| e.as_str())
                .unwrap_or("tool execution failed");
            return Self::bridge_error("tool_error", message);
        }

        let Some(data) = &result.data else {
            return json!({ "chunks": [] });
        };

        match result.tool.as_str() {
            "index_lookup" => {
                // K1: native results are now object-shaped ({chunks, hint…})
                // — the sandbox only ever sees the chunk list.
                let inner = data.get("chunks").unwrap_or(data);
                json!({ "chunks": chunks_with_content_field(inner) })
            }
            // grep: full payload (total_hits / line hits) — do not strip to list.
            "doc_grep" => data.clone(),
            "lexical_retrieval" => {
                if let Some(obj) = data.as_object() {
                    if obj.contains_key("chunks") {
                        return json!({
                            "chunks": chunks_with_content_field(
                                obj.get("chunks").unwrap_or(&Value::Null)
                            )
                        });
                    }
                }
                json!({ "chunks": chunks_with_content_field(data) })
            }
            "web_search" | "web_fetch" | "conversation_history_load" | "user_profile_load" => {
                data.clone()
            }
            // Jev-wiki ops return object payloads (coordinates/results), not
            // chunk lists — pass through verbatim.
            "route" | "facet" | "doc_read" => data.clone(),
            _ => json!({ "chunks": data }),
        }
    }
}

/// doc_ids of a ledger entry: top-level `doc_id` (read) plus every `doc_id`
/// in candidates/chunks/hits rows — deduped, order-preserved.
fn evidence_doc_ids(data: &Value) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut push = |v: &Value| {
        if let Some(s) = v.as_str()
            && !out.iter().any(|d| d == s)
        {
            out.push(s.to_string());
        }
    };
    if let Some(d) = data.get("doc_id") {
        push(d);
    }
    for key in ["candidates", "chunks", "hits", "results"] {
        if let Some(rows) = data.get(key).and_then(|v| v.as_array()) {
            for row in rows {
                if let Some(d) = row.get("doc_id") {
                    push(d);
                }
            }
        }
    }
    out
}

/// Read a caller-supplied string-array arg (e.g. `doc_ids`); absent → empty.
fn caller_string_array(args: &Value, field: &str) -> Vec<String> {
    args.get(field)
        .and_then(|v| v.as_array())
        .map(|items| {
            items
                .iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

fn chunks_with_content_field(data: &Value) -> Value {
    let items = match data {
        Value::Array(items) => items.clone(),
        other => vec![other.clone()],
    };

    Value::Array(
        items
            .into_iter()
            .map(|mut item| {
                if let Some(obj) = item.as_object_mut() {
                    if let Some(text) = obj.remove("text") {
                        obj.insert("content".to_string(), text);
                    }
                }
                item
            })
            .collect(),
    )
}

#[async_trait]
impl HostBridge for RuntimeBridge {
    async fn call(&self, method: &str, args: Value) -> Value {
        let started = std::time::Instant::now();
        let canonical = method;

        // Evidence-ledger ops (ADR-0012 §3.5): run-local state, no data-plane
        // dispatch. `note`/`answer` apply the verbatim gate; `ledger` renders.
        // They still record a captured ToolResult — required-action gates,
        // bridge-call accounting, and trace surfaces see them like any call.
        match canonical {
            "ledger" | "note" | "answer" => {
                let data = {
                    let mut ledger = self.evidence.lock().unwrap_or_else(|e| e.into_inner());
                    match canonical {
                        "ledger" => json!({ "ledger": ledger.render_ledger() }),
                        "note" => {
                            let eid =
                                args.get("eid").and_then(|v| v.as_str()).unwrap_or("");
                            let quote =
                                args.get("quote").and_then(|v| v.as_str()).unwrap_or("");
                            let supports =
                                args.get("supports").and_then(|v| v.as_str()).unwrap_or("");
                            let out = ledger.note(eid, quote, supports);
                            if out.starts_with("error") {
                                json!({ "error": out })
                            } else {
                                json!({ "result": out })
                            }
                        }
                        _ => match ledger.answer(&args) {
                            Ok(text) => json!({ "answer": text }),
                            Err(e) => json!({ "error": e }),
                        },
                    }
                };
                return self.finish_local_op(canonical, &args, data);
            }
            // ADR-0012 §4 stage-document node: write-side, workspace-bound.
            // Scope truth is auth.workspace_id — a caller-supplied workspace
            // id is never trusted (same fail-closed rule as doc_scope).
            "stage_document" => {
                let data = 'out: {
                    let Some(workspace_id) = self.auth.workspace_id() else {
                        break 'out Self::bridge_error(
                            "workspace_required",
                            "stage_document requires a workspace-scoped session",
                        );
                    };
                    let Some(port) = self.runtime.stage_document() else {
                        break 'out Self::bridge_error(
                            "not_configured",
                            "stage_document port is not configured on this runtime",
                        );
                    };
                    let title = args
                        .get("title")
                        .and_then(|v| v.as_str())
                        .unwrap_or_default();
                    let markdown = args
                        .get("markdown")
                        .and_then(|v| v.as_str())
                        .unwrap_or_default();
                    match port
                        .stage(&self.auth, workspace_id, title, markdown)
                        .await
                    {
                        Ok(document_id) => json!({
                            "document_id": document_id,
                            "workspace_id": workspace_id.to_string(),
                            "origin": "dag_stage",
                            "status": "queued",
                        }),
                        Err(message) => Self::bridge_error("stage_failed", message),
                    }
                };
                return self.finish_local_op(canonical, &args, data);
            }
            _ => {}
        }

        let tool_call = match self.method_to_tool_call(method, &args) {
            Ok(call) => call,
            Err(err) => return err,
        };

        // M3: an identical literal probe that already returned 0 hits in this
        // run is refused without dispatch — the model must change strategy
        // (route/facet/read, reword, semantic counterpart), not replay a
        // known-dead query. Keyed on grep (the wiki `rg` word-face channel).
        if canonical == "grep" {
            let pattern = args
                .get("pattern")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .unwrap_or_default();
            if self
                .zero_hit_queries
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .contains(pattern)
            {
                let data = Self::bridge_error(
                    "duplicate_zero_hit_query",
                    "该 pattern 已检索过且 0 命中，不可原句重试：字面缺席按语义对应物改写探针、换 route/facet 换通道、或拆更短的种子词；多轮对话先回看上文答案是否已含该数据。",
                );
                return self.finish_local_op(canonical, &args, data);
            }
        }

        let result = tools::dispatch(&self.runtime, &self.auth, &tool_call).await;

        // M3: record grep 0-hit patterns for the duplicate guard above.
        if canonical == "grep" {
            let empty = result
                .data
                .as_ref()
                .and_then(|d| d.get("total_hits"))
                .and_then(|h| h.as_u64())
                .map(|h| h == 0)
                .unwrap_or(false);
            if empty {
                if let Some(pattern) = args.get("pattern").and_then(|v| v.as_str()) {
                    self.zero_hit_queries
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .insert(pattern.trim().to_string());
                }
            }
        }

        self.captured_results
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(result.clone());
        self.captured_calls
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(CapturedBridgeCall {
                method: canonical.to_string(),
                query: Self::extract_query(method, &args),
                result: result.clone(),
            });
        let mut data = Self::tool_result_to_bridge_data(&result);

        // §3.5: evidence-producing ops auto-register a ledger entry stamped
        // `eN` on the result the sandbox sees — note() quotes fold-match
        // against this serialized content.
        const EVIDENCE_METHODS: &[&str] = &["route", "facet", "grep", "read"];
        if EVIDENCE_METHODS.contains(&canonical)
            && matches!(result.status, contracts::ToolStatus::Ok)
        {
            let mut ledger = self.evidence.lock().unwrap_or_else(|e| e.into_inner());
            let doc_ids = evidence_doc_ids(&data);
            let content = serde_json::to_string(&data).unwrap_or_default();
            let eid = ledger.register(canonical, &args, doc_ids, content);
            data["eid"] = json!(eid);
        }

        // K2: inject retrieval-log alias (`#1 #2 …`) into chunk lists the sandbox sees.
        const ALIASED_METHODS: &[&str] = &["grep"];
        if ALIASED_METHODS.contains(&canonical)
            && let Some(items) = data.get_mut("chunks").and_then(|v| v.as_array_mut())
        {
            {
                let mut seen = self
                    .seen_chunk_aliases
                    .lock()
                    .unwrap_or_else(|e| e.into_inner());
                for item in items.iter_mut() {
                    let members = super::visibility::member_ids_from_item(item);
                    if members.is_empty() {
                        continue;
                    }
                    // Reseen if **any** member already registered (S+L closure).
                    let prev = members.iter().find_map(|m| seen.get(m).cloned());
                    if let Some(prev_alias) = prev {
                        item["alias"] = json!(prev_alias.clone());
                        item["reseen"] = json!(prev_alias);
                        item["body_omitted"] = json!(true);
                        if let Some(obj) = item.as_object_mut() {
                            if let Some(t) = obj.get_mut("text") {
                                *t = json!("");
                            }
                            if let Some(t) = obj.get_mut("content") {
                                *t = json!("");
                            }
                        }
                    } else {
                        let n = self
                            .alias_counter
                            .fetch_add(1, std::sync::atomic::Ordering::Relaxed)
                            + 1;
                        let alias = format!("#{n}");
                        item["alias"] = json!(alias.clone());
                        for m in members {
                            seen.insert(m, alias.clone());
                        }
                    }
                }
            }
            // U-P1: expand / card / stub (adjacent always expand).
            let mut bodies = self
                .seen_chunk_bodies
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            let (exp_n, card_n, stub_n, exp_chars) = super::visibility::apply_visibility_to_chunks(
                items,
                &mut bodies,
                super::visibility::EXPAND_CHAR_BUDGET_PER_CALL,
            );
            if let Some(obj) = data.as_object_mut() {
                obj.insert("visibility_expanded_n".into(), json!(exp_n));
                obj.insert("visibility_card_n".into(), json!(card_n));
                obj.insert("visibility_stub_n".into(), json!(stub_n));
                obj.insert("visibility_expand_chars".into(), json!(exp_chars));
            }
        }

        // Evidence knockout (optional): strip suppressed chunks before Python print.
        // Counters live in the agent-loop ledger; do not re-count when aligning captures.
        if let Some(apply) = &self.knockout_apply {
            apply(&mut data);
        }

        let chunk_count = data
            .get("chunks")
            .and_then(|c| c.as_array())
            .map(|a| a.len())
            .unwrap_or(0);

        info!(
            bridge_method = canonical,
            bridge_tool = %tool_call.tool,
            bridge_elapsed_ms = started.elapsed().as_millis() as u64,
            bridge_chunk_count = chunk_count,
            "sandbox retrieval bridge call"
        );

        data
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use avrag_rag_core_ports::{JevError, JevPort, JevResponse, NoulQuestion};
    use avrag_retrieval_data_plane::{
        Bm25SearchOutput, Bm25SearchRequest, Bm25SearchTrace, ScoredChunk,
    };
    use contracts::auth_runtime::{SubjectKind, UserId};
    use std::collections::BTreeMap;
    use uuid::Uuid;

    struct StubDataPlane {
        chunk_id: uuid::Uuid,
        doc_id: uuid::Uuid,
    }

    fn stub_chunk(content: &str, chunk_id: Uuid, doc_id: Uuid) -> ScoredChunk {
        ScoredChunk {
            chunk_id,
            doc_id,
            content: content.to_string(),
            score: 0.95,
            source: "stub".to_string(),
            page: Some(1),
            chunk_type: "text".to_string(),
            asset_id: None,
            caption: None,
            image_path: None,
            parser_backend: None,
            source_locator: None,
            parse_run_id: None,
            cursor: None,
            member_chunk_ids: vec![],
        }
    }

    #[async_trait]
    impl avrag_retrieval_data_plane::RetrievalReadPort for StubDataPlane {
        async fn search_bm25(
            &self,
            _request: Bm25SearchRequest,
        ) -> anyhow::Result<Bm25SearchOutput> {
            Ok(Bm25SearchOutput {
                chunks: vec![stub_chunk("bridge hit", self.chunk_id, self.doc_id)],
                trace: Bm25SearchTrace {
                    backend: "stub".to_string(),
                    raw_hit_count: 1,
                    hydrated_hit_count: 1,
                    fallback_reason: None,
                },
            })
        }

        async fn count_text_chunks(
            &self,
            _auth: &AuthContext,
            _doc_ids: &[Uuid],
        ) -> anyhow::Result<usize> {
            Ok(10)
        }

        async fn facet_label_counts(
            &self,
            _auth: &AuthContext,
            _theta: f64,
            _doc_ids: &[Uuid],
        ) -> anyhow::Result<Vec<avrag_retrieval_data_plane::FacetLabelCount>> {
            Ok(vec![avrag_retrieval_data_plane::FacetLabelCount {
                axis: "subject".to_string(),
                label: "person".to_string(),
                n: 1,
            }])
        }

        async fn facet_chunk_rows(
            &self,
            _auth: &AuthContext,
            _labels: &[(String, String)],
            _theta: f64,
            _doc_ids: &[Uuid],
        ) -> anyhow::Result<Vec<avrag_retrieval_data_plane::FacetChunkRow>> {
            Ok(vec![avrag_retrieval_data_plane::FacetChunkRow {
                chunk_id: self.chunk_id,
                doc_id: self.doc_id,
                axis: "subject".to_string(),
                label: "person".to_string(),
                p: 0.9,
                body_offset: Some(0),
                body_len: Some(10),
                head: Some("bridge hit head".to_string()),
            }])
        }

        async fn list_text_chunks(
            &self,
            _auth: &AuthContext,
            doc_ids: &[Uuid],
        ) -> anyhow::Result<Vec<ScoredChunk>> {
            if !doc_ids.contains(&self.doc_id) {
                return Ok(Vec::new());
            }
            Ok(vec![stub_chunk("scan hit", self.chunk_id, self.doc_id)])
        }
    }

    /// Answers facet-label questions with a fixed probability map.
    struct StubJev {
        answers: BTreeMap<String, f64>,
    }

    #[async_trait]
    impl avrag_rag_core_ports::JevPort for StubJev {
        async fn evaluate(
            &self,
            _auth: &AuthContext,
            _feature: &str,
            _stage: &str,
            _state: serde_json::Value,
            _questions: &BTreeMap<String, avrag_rag_core_ports::NoulQuestion>,
        ) -> Result<avrag_rag_core_ports::JevResponse, avrag_rag_core_ports::JevError> {
            Ok(avrag_rag_core_ports::JevResponse {
                model: "stub".to_string(),
                answers: self.answers.clone(),
                input_tokens: 1,
                output_tokens: 1,
            })
        }
    }

    fn make_route_runtime() -> Arc<RagRuntime> {
        let chunk_id = Uuid::from_u128(1);
        let doc_id = Uuid::parse_str("00000000-0000-0000-0000-000000000010").unwrap();
        let data_plane: Arc<dyn avrag_retrieval_data_plane::RetrievalReadPort> =
            Arc::new(StubDataPlane { chunk_id, doc_id });
        let config = crate::test_doubles::test_rag_config().with_jev(Some(Arc::new(StubJev {
            answers: BTreeMap::from([("subject:person".to_string(), 0.9)]),
        })));
        Arc::new(RagRuntime::with_data_plane(config, data_plane))
    }

    fn make_runtime() -> Arc<RagRuntime> {
        let config = crate::test_doubles::test_rag_config();
        let chunk_id = Uuid::from_u128(1);
        let doc_id = Uuid::parse_str("00000000-0000-0000-0000-000000000010").unwrap();
        let data_plane: Arc<dyn avrag_retrieval_data_plane::RetrievalReadPort> =
            Arc::new(StubDataPlane { chunk_id, doc_id });
        Arc::new(RagRuntime::with_data_plane(config, data_plane))
    }

    fn make_auth() -> AuthContext {
        AuthContext::new(UserId::new(Uuid::from_u128(9)), SubjectKind::System)
    }

    struct EmptyDataPlane;

    #[async_trait]
    impl avrag_retrieval_data_plane::RetrievalReadPort for EmptyDataPlane {
        async fn search_bm25(
            &self,
            _request: Bm25SearchRequest,
        ) -> anyhow::Result<Bm25SearchOutput> {
            Ok(Bm25SearchOutput {
                chunks: vec![],
                trace: Bm25SearchTrace {
                    backend: "stub".to_string(),
                    raw_hit_count: 0,
                    hydrated_hit_count: 0,
                    fallback_reason: None,
                },
            })
        }

        async fn count_text_chunks(
            &self,
            _auth: &AuthContext,
            _doc_ids: &[Uuid],
        ) -> anyhow::Result<usize> {
            Ok(0)
        }

        async fn list_text_chunks(
            &self,
            _auth: &AuthContext,
            _doc_ids: &[Uuid],
        ) -> anyhow::Result<Vec<ScoredChunk>> {
            Ok(vec![])
        }
    }

    #[tokio::test]
    async fn duplicate_zero_hit_grep_pattern_is_refused() {
        let data_plane: Arc<dyn avrag_retrieval_data_plane::RetrievalReadPort> =
            Arc::new(EmptyDataPlane);
        let runtime = Arc::new(RagRuntime::with_data_plane(
            crate::test_doubles::test_rag_config(),
            data_plane,
        ));
        let doc_scope = vec!["00000000-0000-0000-0000-000000000010".to_string()];
        let shared = Arc::new(std::sync::Mutex::new(std::collections::HashSet::new()));
        let bridge = RuntimeBridge::new(runtime, make_auth(), doc_scope)
            .with_zero_hit_queries(Arc::clone(&shared));

        let first = bridge.call("grep", json!({"pattern": "不存在的词"})).await;
        assert_eq!(first["total_hits"], 0);

        let second = bridge.call("grep", json!({"pattern": "不存在的词"})).await;
        assert_eq!(second["error"]["code"], "duplicate_zero_hit_query");

        // A different pattern still dispatches (guard is per exact pattern).
        let third = bridge.call("grep", json!({"pattern": "别的词"})).await;
        assert!(third.get("error").is_none(), "{third}");
        assert_eq!(shared.lock().unwrap().len(), 2);
    }

    #[test]
    fn bridge_retrieval_methods_are_subset_of_shim() {
        let host = RuntimeBridge::supported_method_names();
        let shim = avrag_code_interpreter::bridge_shim_client_method_names();
        for m in host {
            assert!(
                shim.contains(m),
                "host retrieval method {m} missing from shim: {shim:?}"
            );
        }
        // Retired retrieval paradigms must not resurface on either side.
        for banned in [
            "dense",
            "graph_search",
            "chunk_fetch",
            "read_lines",
            "doc_scan",
            "doc_summary",
            "struct_catalog",
            "struct_query",
        ] {
            assert!(!host.contains(&banned), "{banned} still on host");
            assert!(!shim.contains(&banned), "{banned} still on shim");
        }
        // Web/memory/fs live on the composite SacHostBridge (agent-loop).
        for extra in ["web", "fetch", "history", "user_profile", "save", "load"] {
            assert!(shim.contains(&extra), "shim must list {extra}");
            assert!(
                !host.contains(&extra),
                "RuntimeBridge must not claim {extra} (no web/memory/fs port)"
            );
        }
    }

    #[tokio::test]
    async fn runtime_bridge_route_returns_coordinate_candidates() {
        let runtime = make_route_runtime();
        let doc_scope = vec!["00000000-0000-0000-0000-000000000010".to_string()];
        let bridge = RuntimeBridge::new(runtime, make_auth(), doc_scope);
        let data = bridge
            .call(
                "route",
                json!({"query": "who is involved", "doc_ids": ["00000000-0000-0000-0000-000000000010"]}),
            )
            .await;
        assert_eq!(data["pool_size"], 1, "{data}");
        let cands = data["candidates"].as_array().expect("candidates array");
        assert_eq!(cands.len(), 1);
        assert_eq!(
            cands[0]["chunk_id"],
            "00000000-0000-0000-0000-000000000001"
        );
        assert_eq!(cands[0]["doc_id"], "00000000-0000-0000-0000-000000000010");
        assert_eq!(cands[0]["offset"], 0);
    }

    #[tokio::test]
    async fn runtime_bridge_grep_returns_full_payload() {
        // grep (doc_scan 继任者): 沙箱拿到完整载荷——total_hits 精确计数、
        // 行号命中，不削成行列表（计数语义不能被 chunks 化丢失）。
        let runtime = make_runtime();
        let doc_scope = vec!["00000000-0000-0000-0000-000000000010".to_string()];
        let bridge = RuntimeBridge::new(runtime, make_auth(), doc_scope);
        let data = bridge.call("grep", json!({"pattern": "scan"})).await;
        assert_eq!(data["total_hits"], 1, "{data}");
        assert_eq!(data["returned"], 1, "{data}");
        assert_eq!(data["truncated"], false, "{data}");
        let hits = data["hits"].as_array().expect("hits array");
        assert_eq!(hits[0]["line"], 1);
        assert_eq!(hits[0]["text"], "scan hit");
    }

    #[test]
    fn removed_methods_are_unknown() {
        let runtime = make_runtime();
        let bridge = RuntimeBridge::new(runtime, make_auth(), vec![]);
        for method in [
            "lexical",
            "dense",
            "doc_summary",
            "struct_catalog",
            "struct_query",
            "graph_search",
            "chunk_fetch",
            "read_lines",
        ] {
            let err = bridge
                .method_to_tool_call(method, &json!({"query": "x", "chunk_id": "c"}))
                .expect_err("removed method");
            assert_eq!(err["error"]["code"], "unknown_method", "{method}: {err}");
        }
    }

    #[tokio::test]
    async fn runtime_bridge_forces_doc_scope() {
        let runtime = make_route_runtime();
        let forced_scope = vec!["00000000-0000-0000-0000-000000000099".to_string()];
        let bridge = RuntimeBridge::new(runtime, make_auth(), forced_scope.clone());
        let call = bridge
            .method_to_tool_call(
                "route",
                &json!({"query": "x", "doc_ids": ["00000000-0000-0000-0000-000000000099"]}),
            )
            .expect("tool call");
        let args: contracts::RouteArgs = serde_json::from_value(call.args).unwrap();
        assert_eq!(args.doc_ids, forced_scope);
    }

    #[test]
    fn grep_caller_doc_ids_outside_scope_narrowed_to_scope() {
        // The codegen sandbox requests a doc id outside the session scope; the bridge
        // must not honor the request. With fail-closed intersection semantics the
        // resolved doc set is empty, so the doc-centric tool rejects the call rather
        // than widening to the whole session scope.
        let runtime = make_runtime();
        let scope = vec!["00000000-0000-0000-0000-000000000010".to_string()];
        let bridge = RuntimeBridge::new(runtime, make_auth(), scope.clone());
        let err = bridge
            .method_to_tool_call(
                "grep",
                &json!({"pattern": "x", "doc_ids": ["00000000-0000-0000-0000-000000000099"]}),
            )
            .expect_err("out-of-scope caller must fail closed");
        assert_eq!(err["error"]["code"], "invalid_args");
    }

    #[test]
    fn grep_empty_caller_uses_full_scope() {
        let runtime = make_runtime();
        let scope = vec!["00000000-0000-0000-0000-000000000010".to_string()];
        let bridge = RuntimeBridge::new(runtime, make_auth(), scope.clone());
        let call = bridge
            .method_to_tool_call("grep", &json!({"pattern": "x"}))
            .expect("tool call");
        let args: contracts::DocGrepArgs = serde_json::from_value(call.args).unwrap();
        assert_eq!(args.doc_ids, scope);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn interpreter_hits_runtime_bridge_end_to_end() {
        let runtime = make_runtime();
        let bridge = Arc::new(RuntimeBridge::new(
            runtime,
            make_auth(),
            vec!["00000000-0000-0000-0000-000000000010".to_string()],
        ));
        let interpreter = avrag_code_interpreter::CodeInterpreter::new().with_timeout(10);
        let code = r#"
hits = await client.grep(pattern="scan")
import json
print(json.dumps(hits))
"#;
        let result = interpreter.execute_with_bridge(code, bridge).await.unwrap();
        assert!(result.success, "stderr={}", result.stderr);
        assert!(
            result.stdout.contains("scan hit"),
            "stdout={}",
            result.stdout
        );
        assert!(
            result
                .stdout
                .contains("00000000-0000-0000-0000-000000000001")
        );
    }

    // ---- K2: retrieval-log alias injection ----------------------------------

    #[tokio::test]
    async fn aliases_increment_across_methods_within_one_worker() {
        // Stub plane always returns the same chunk_id: first hit assigns #1;
        // later hits are reseen (same alias, body omitted) — multi-round P0.
        let runtime = make_runtime();
        let doc_scope = vec!["00000000-0000-0000-0000-000000000010".to_string()];
        let bridge = RuntimeBridge::new(runtime, make_auth(), doc_scope);

        let l1 = bridge.call("grep", json!({"pattern": "scan"})).await;
        let l2 = bridge.call("grep", json!({"pattern": "scan"})).await;
        let l3 = bridge.call("grep", json!({"pattern": "scan"})).await;

        let alias_of = |data: &Value| data["chunks"][0]["alias"].as_str().unwrap().to_string();
        assert_eq!(alias_of(&l1), "#1");
        assert_eq!(
            alias_of(&l2),
            "#1",
            "same stub chunk_id reseens first alias"
        );
        assert!(
            l2["chunks"][0].get("reseen").is_some(),
            "second grep should mark reseen: {}",
            l2
        );
        assert_eq!(alias_of(&l3), "#1", "third grep shares reseen alias");
    }

    #[tokio::test]
    async fn two_workers_have_independent_alias_namespaces() {
        let runtime = make_runtime();
        let doc_scope = vec!["00000000-0000-0000-0000-000000000010".to_string()];
        let counter_a = Arc::new(std::sync::atomic::AtomicU64::new(0));
        let counter_b = Arc::new(std::sync::atomic::AtomicU64::new(0));
        let worker_a = RuntimeBridge::new(Arc::clone(&runtime), make_auth(), doc_scope.clone())
            .with_alias_counter(Arc::clone(&counter_a));
        let worker_b = RuntimeBridge::new(runtime, make_auth(), doc_scope)
            .with_alias_counter(Arc::clone(&counter_b));

        let a1 = worker_a.call("grep", json!({"pattern": "scan"})).await;
        let a2 = worker_a.call("grep", json!({"pattern": "scan"})).await;
        let b1 = worker_b.call("grep", json!({"pattern": "scan"})).await;

        assert_eq!(a1["chunks"][0]["alias"], "#1");
        assert_eq!(
            a2["chunks"][0]["alias"],
            "#1",
            "reseen keeps first alias within worker"
        );
        assert!(a2["chunks"][0].get("reseen").is_some());
        assert_eq!(b1["chunks"][0]["alias"], "#1", "per-worker namespace");
        // Only one *new* alias assignment per worker (second a-call reseens).
        assert_eq!(counter_a.load(std::sync::atomic::Ordering::Relaxed), 1);
        assert_eq!(counter_b.load(std::sync::atomic::Ordering::Relaxed), 1);
    }

    // ---- §3.5: evidence ledger ----------------------------------------------

    #[tokio::test]
    async fn evidence_ops_stamp_eid_and_note_roundtrips() {
        let runtime = make_runtime();
        let doc_scope = vec!["00000000-0000-0000-0000-000000000010".to_string()];
        let bridge = RuntimeBridge::new(runtime, make_auth(), doc_scope);

        let g1 = bridge.call("grep", json!({"pattern": "scan"})).await;
        let g2 = bridge.call("grep", json!({"pattern": "scan"})).await;
        assert_eq!(g1["eid"], "e1", "{g1}");
        assert_eq!(g2["eid"], "e2", "{g2}");
        // Non-evidence ops carry no eid.
        let led = bridge.call("ledger", json!({})).await;
        assert!(led.get("eid").is_none(), "{led}");

        // note: verbatim ≥20-char fragment of the entry content passes.
        let ok = bridge
            .call(
                "note",
                json!({
                    "eid": "e1",
                    "quote": "00000000-0000-0000-0000-000000000010",
                    "supports": "doc identity",
                }),
            )
            .await;
        assert_eq!(ok["result"], "ok n1", "{ok}");

        // note: non-verbatim quote rejected (A4).
        let bad = bridge
            .call(
                "note",
                json!({"eid": "e1", "quote": "paraphrased evidence that never appeared"}),
            )
            .await;
        assert!(bad["error"].as_str().unwrap().contains("verbatim"), "{bad}");

        // answer: claim on registered note passes; dangling claim rejected.
        let pass = bridge
            .call(
                "answer",
                json!({
                    "conclusion": "scan hit lives in doc 010",
                    "claims": [{"text": "doc id observed", "note_ids": ["n1"]}],
                }),
            )
            .await;
        assert!(pass["answer"].as_str().unwrap().contains("n1"), "{pass}");
        let rej = bridge
            .call(
                "answer",
                json!({"conclusion": "c", "claims": [{"text": "unsupported"}]}),
            )
            .await;
        assert!(rej["error"].as_str().unwrap().contains("note_ids"), "{rej}");

        // ledger renders registered entries + notes.
        let led = bridge.call("ledger", json!({})).await;
        let text = led["ledger"].as_str().unwrap();
        assert!(text.contains("e1"), "{text}");
        assert!(text.contains("n1"), "{text}");
    }

    // ── ADR-0012 §4: stage_document write node ────────────────────────

    struct RecordingStagePort {
        seen: Mutex<Vec<(Uuid, String, String)>>,
    }

    #[async_trait]
    impl avrag_rag_core_ports::StageDocumentPort for RecordingStagePort {
        async fn stage(
            &self,
            _auth: &AuthContext,
            workspace_id: Uuid,
            title: &str,
            markdown: &str,
        ) -> Result<String, String> {
            self.seen
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .push((workspace_id, title.to_string(), markdown.to_string()));
            Ok("doc-staged-1".to_string())
        }
    }

    fn workspace_auth() -> AuthContext {
        AuthContext::new(UserId::new(Uuid::from_u128(9)), SubjectKind::System)
            .with_workspace_scope(Uuid::from_u128(77))
    }

    #[tokio::test]
    async fn stage_document_persists_and_returns_document_id() {
        let seen = Arc::new(RecordingStagePort {
            seen: Mutex::new(Vec::new()),
        });
        let config = crate::test_doubles::test_rag_config()
            .with_stage_document(Some(seen.clone()));
        let plane: Arc<dyn avrag_retrieval_data_plane::RetrievalReadPort> =
            Arc::new(StubDataPlane {
                chunk_id: Uuid::from_u128(1),
                doc_id: Uuid::parse_str("00000000-0000-0000-0000-000000000010").unwrap(),
            });
        let runtime = Arc::new(RagRuntime::with_data_plane(config, plane));
        let bridge = RuntimeBridge::new(runtime, workspace_auth(), vec![]);

        let out = bridge
            .call(
                "stage_document",
                json!({"title": "R1 综合", "markdown": "# 发现\n…"}),
            )
            .await;
        assert_eq!(out["document_id"], "doc-staged-1", "{out}");
        assert_eq!(out["origin"], "dag_stage", "{out}");
        assert_eq!(out["status"], "queued", "{out}");
        assert_eq!(
            out["workspace_id"],
            Uuid::from_u128(77).to_string(),
            "{out}"
        );
        let calls = seen.seen.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].0, Uuid::from_u128(77), "auth workspace wins");
        assert_eq!(calls[0].1, "R1 综合");
        assert_eq!(calls[0].2, "# 发现\n…");
    }

    #[tokio::test]
    async fn stage_document_requires_workspace_scope() {
        // Caller-supplied workspace_id is never trusted; no auth scope → error.
        let runtime = make_runtime();
        let bridge = RuntimeBridge::new(runtime, make_auth(), vec![]);
        let out = bridge
            .call(
                "stage_document",
                json!({"title": "t", "markdown": "m", "workspace_id": "x"}),
            )
            .await;
        assert_eq!(out["error"]["code"], "workspace_required", "{out}");
    }

    #[tokio::test]
    async fn stage_document_without_port_reports_not_configured() {
        let runtime = make_runtime();
        let bridge = RuntimeBridge::new(runtime, workspace_auth(), vec![]);
        let out = bridge
            .call("stage_document", json!({"title": "t", "markdown": "m"}))
            .await;
        assert_eq!(out["error"]["code"], "not_configured", "{out}");
    }
}
