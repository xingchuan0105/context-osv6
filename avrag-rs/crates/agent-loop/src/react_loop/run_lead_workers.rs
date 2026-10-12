//! Lead + Workers retrieve path (W1–W4).
//!
//! Design: `docs/plans/2026-08-11-lead-rag-web-workers-design.md`.
//!
//! - PlanGate: 1 retrieval Brief per channel; optional base_tools host leaf
//! - Workers: RAG short SaC; Web multi-query host search (**with CRW**); dual spawn-isolated
//! - PackGate → optional **1× re-brief** (host structural) → synthesis
//! - Budget: product **rounds** (`max_iterations`); no synthesis token reserve
//! - Telemetry: PackGate outcomes, plan usage, brief rejects

use std::panic::AssertUnwindSafe;
use std::sync::Arc;
use std::time::Instant;

use avrag_llm::ChatMessage;
use avrag_llm::LlmUsage;
use common::AppError;
use contracts::{ToolResult, ToolStatus};
use futures::future::join_all;
use futures::FutureExt;
use serde_json::json;

use super::config::{
    mode_has_rag_primitives, mode_has_web_primitives, LoopExitConfig, ModeConfig, RetrieveStrategy,
};
use super::hooks::LoopHooks;
use super::iteration::IterationState;
use super::lead_plan;
use super::prompt_assets;
use super::sdk_gate::sdk_primitives_for_caps;
use super::session_fs;
use super::telemetry::ReActIterationRecord;
use super::{ReActLoop, truncate_preview};
use crate::events::{AgentEvent, AgentEventSink};
use crate::lead_workers::{
    apply_pack_gate, classify_retrieval_intent, count_tool_ok, effective_web_queries,
    hits_to_evidence_items, merge_search_responses, ActivatedCaps, Coverage, DocScopeSummary,
    EvidenceItem, EvidencePack, LeadPlanContext, PackGateOutcome, PreferredSource, RetrievalIntent,
    SubTask, TaskBrief, validate_task_brief,
};
use crate::progress::{ProgressKind, WorkFact};
use crate::runtime::AgentRequest;
use tokio_util::sync::CancellationToken;

/// Hard host cap: at most one re-brief wave (design D4).
pub(super) const MAX_REBRIEF_WAVES: u8 = 1;

/// D5 digest path: `doc_read` explicit window size (the tool's own 64K cap)
/// and a char-volume ceiling — 8 × 64K = 512K chars covers any mounted doc
/// that fits a synthesis context.
const DIGEST_READ_LEN: u64 = 64_000;
const DIGEST_MAX_WINDOWS: usize = 8;

impl ReActLoop {
    /// Lead+Workers retrieve (rag-only / search-only / dual).
    ///
    /// `direct_answer` is always `None` so synthesis authors user prose.
    pub(super) async fn run_lead_workers_retrieve(
        &self,
        mode: &ModeConfig,
        request: &AgentRequest,
        auth: &contracts::auth_runtime::AuthContext,
        _loop_exit: &LoopExitConfig,
        hooks: &dyn LoopHooks,
        cancel: &CancellationToken,
        state: &mut IterationState,
        sink: &dyn AgentEventSink,
    ) -> Result<
        (
            u8,
            u8,
            Option<String>,
            Vec<ReActIterationRecord>,
            LlmUsage,
            super::run_retrieval::BudgetExhaustion,
        ),
        AppError,
    > {
        let wall = Instant::now();
        let mut session_usage = LlmUsage::zeroed();
        let mut run_log = super::run_log::RunEventLog::new();

        let caps = ActivatedCaps {
            rag: mode_has_rag_primitives(mode),
            search: mode_has_web_primitives(mode),
        };

        // --- Lead plan context observation ---
        let plan_ctx = build_plan_context(request, caps);
        let doc_scope_note = if !caps.rag {
            "本轮未激活知识库".to_string()
        } else if plan_ctx.has_docs() {
            format!("已挂载 {} 篇文档（清单如下，非全文）", plan_ctx.doc_scope.len())
        } else {
            "本轮无挂载文档".to_string()
        };
        let workspace_note = plan_ctx
            .workspace_id
            .as_deref()
            .unwrap_or("（未提供 workspace_id）");
        let plan_obs = prompt_assets::lead_plan_context_observation(
            caps.rag,
            caps.search,
            workspace_note,
            &doc_scope_note,
            &plan_ctx.doc_lines(),
        );
        state.messages.push(ChatMessage::user(plan_obs.clone()));

        let mut packs: Vec<EvidencePack> = Vec::new();
        let mut pack_gate_events: Vec<serde_json::Value> = Vec::new();
        // Telemetry surfaces populated by the worker path; digest leaves
        // them at defaults (no plan, no re-brief, no rejects).
        let mut rebrief_used: u8 = 0;
        let mut brief_rejects: Vec<BriefReject> = Vec::new();
        let mut plan_used_host_fallback = false;
        let mut n_base_tool_briefs = 0usize;
        // Resumable cursors collected from this turn's outcomes — digest
        // walks contribute doc+offset; worker paths contribute gap text only.
        let mut resume_docs: Vec<(String, String, u64)> = Vec::new();

        // D5: Jev intent verdict → host dispatch. A confident whole-document
        // ask takes the deterministic `doc_read` walk (single or per-doc);
        // everything else stays on the Lead plan + worker SaC path. The
        // verdict is one `noul` batch — the same judge the facet runtime
        // rides — so a failed or absent judge degrades to the status quo.
        let jev = self
            .deps
            .rag_runtime
            .as_ref()
            .and_then(|r| r.jev());
        // Last turn's resumable cursor (host fact from turn_metadata, picked
        // up by the chat service). Only the judge's resume verdict may use it.
        let stored_resume = request.metadata.get("resume_state").cloned();
        let verdict = classify_retrieval_intent(
            jev.as_ref(),
            auth,
            &request.query,
            caps.rag,
            caps.search,
            &plan_ctx.doc_scope,
            stored_resume.as_ref(),
        )
        .await;
        let title_of = |id: &str| {
            plan_ctx
                .doc_scope
                .iter()
                .find(|d| d.doc_id == id)
                .map(|d| d.title.clone())
                .unwrap_or_default()
        };
        // (doc_id, title, start_offset) — resume cursors enter with a stored
        // offset; fresh digests start at zero.
        let mut resume_scope_hint = false;
        let digest_docs: Vec<(String, String, u64)> = match &verdict.intent {
            RetrievalIntent::DocDigest(id) => vec![(id.clone(), title_of(id), 0)],
            RetrievalIntent::PerDocDigest(ids) => ids
                .iter()
                .map(|id| (id.clone(), title_of(id), 0))
                .collect(),
            RetrievalIntent::Resume(state) => {
                let docs = state
                    .get("docs")
                    .and_then(|d| d.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|d| {
                                let id = d.get("doc_id")?.as_str()?.to_string();
                                // This turn's mount list (when sent) narrows
                                // the cursor — a stale resume doc can't read
                                // a doc the user just unmounted.
                                if !request.doc_scope.is_empty()
                                    && !request.doc_scope.iter().any(|s| s == &id)
                                {
                                    return None;
                                }
                                let off = d.get("next_offset")?.as_u64().unwrap_or(0);
                                let title = d
                                    .get("title")
                                    .and_then(|t| t.as_str())
                                    .map(str::to_string)
                                    .unwrap_or_else(|| title_of(&id));
                                Some((id, title, off))
                            })
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default();
                if docs.is_empty() {
                    // Degraded worker path: nothing deterministic to resume —
                    // hand the Lead the prior gaps as a scope hint instead.
                    resume_scope_hint = true;
                }
                docs
            }
            RetrievalIntent::General => Vec::new(),
        };
        let digest_path = !digest_docs.is_empty();

        if digest_path {
            // Per-doc walks run sequentially — same deterministic read, one
            // pack per doc; synthesis sees them side by side. A judged web
            // need without an active WEB channel lands on each pack as a
            // coverage gap: the body was read, the external leg never ran.
            let web_gap = (verdict.web_needed && !caps.search)
                .then_some("needs_web_channel:inactive");
            let mut outcomes = Vec::with_capacity(digest_docs.len());
            for (i, (doc_id, doc_title, start_offset)) in digest_docs.iter().enumerate() {
                outcomes.push(
                    self.run_doc_digest_read(
                        auth,
                        request,
                        doc_id,
                        doc_title,
                        i,
                        *start_offset,
                        web_gap,
                        cancel,
                        sink,
                        &mut run_log,
                    )
                    .await,
                );
            }
            for o in &outcomes {
                pack_gate_events.push(pack_gate_json(o));
                if let Some(cur) = &o.resume_cursor {
                    resume_docs.push(cur.clone());
                }
            }
            apply_wave_outcomes(state, &mut packs, outcomes, 0, &mut run_log);
        } else {
        // Verdict rides the plan channel: Lead sees the judged shape
        // (web need / fell_back) as a host observation, not a self-report.
        if verdict.web_needed {
            state.messages.push(ChatMessage::user(
                prompt_assets::intent_verdict_web_observation(caps.search),
            ));
        }
        // Resume without a deterministic cursor: the prior turn's gaps tell
        // the Lead which scope remains instead of re-walking what was read.
        if resume_scope_hint {
            if let Some(prev) = stored_resume.as_ref() {
                state.messages.push(ChatMessage::user(
                    prompt_assets::resume_scope_observation(prev),
                ));
            }
        }
        // Lead LLM plan → retrieval + base_tools briefs.
        // Empty retrieval = BASE-only short path. LLM fail → host_fb.
        // Budget is **rounds** (mode max_iterations); no synthesis token reserve.
        //
        // Model split (2026-08-17): the Lead plans on the **synthesis** client
        // (primary model, thinking on/max) — plan quality (decomposition,
        // routing, JSON discipline) is the Lead's job and belongs to the
        // stronger model. Only Worker SaC / retrieval-loop turns ride the
        // retrieve override (`with_retrieve_llm`, thinking off).
        let host_fb = host_default_briefs(&request.query, caps);
        let plan = lead_plan::fetch_lead_briefs(
            &self.synthesis_llm,
            request,
            caps,
            &plan_obs,
            host_fb,
            &mut run_log,
        )
        .await;
        session_usage.accumulate(&plan.usage);
        plan_used_host_fallback = plan.used_host_fallback;
        n_base_tool_briefs = plan.base_tool_briefs.len();

        // Host BASE tools leaf (weather / calculator / user_context) when the
        // Lead plan explicitly routes a brief to `base_tools`. The concrete tool
        // and its argument come from the brief itself (LLM-decided); the host
        // does no keyword/char intent guessing.
        if !plan.base_tool_briefs.is_empty() {
            self.run_base_tool_briefs(&plan.base_tool_briefs, request, state, &mut run_log)
                .await;
        }


        // Wave 0 (RAG ∥ Web when both present; panic-isolated)
        // Pack alias numbering continues the delivery replay stream
        // (helpers::selected::alias_chunk_ids_in_order over state.tool_results).
        let alias_offset =
            crate::helpers::selected::alias_chunk_ids_in_order(&state.tool_results).len();
        let (wave0, u0, rejects0, gates0) = self
            .dispatch_worker_wave(
                mode,
                auth,
                request,
                &plan.retrieval_briefs,
                caps,
                hooks,
                cancel,
                sink,
                /*rebrief*/ false,
                // Dead on wave 0 (is_rebrief=false); the re-brief block below
                // recomputes the tool from actual wave-0 usage.
                "lexical_retrieval",
                alias_offset,
            )
            .await;
        session_usage.accumulate(&u0);
        log_wave_outcomes(&mut run_log, 0, &plan.retrieval_briefs, &wave0, &rejects0);
        brief_rejects.extend(rejects0);
        pack_gate_events.extend(gates0);
        apply_wave_outcomes(state, &mut packs, wave0, 0, &mut run_log);

        // Host structural re-brief ≤1, facet-granular: only sub-tasks that ran
        // and came back empty/insufficient. Does not invent sub-tasks Lead
        // intentionally omitted.
        let rebrief_targets = packs_needing_rebrief(&packs);
        if !rebrief_targets.is_empty() && rebrief_used < MAX_REBRIEF_WAVES && !cancel.is_cancelled()
        {
            rebrief_used = 1;
            run_log.push(super::run_log::RunEventKind::RebriefWave {
                targets: rebrief_targets.clone(),
            });
            let rebrief_briefs =
                host_rebrief_briefs(&packs, &rebrief_targets, &plan.retrieval_briefs);
            if !rebrief_briefs.is_empty() {
                // Tool choice from wave-0 usage facts: first unused tool wins
                // (a re-run with the same dead tool is a wasted wave).
                let stats = prior_tool_stats(&state.tool_results);
                let tool_id = rebrief_tool_choice(stats);
                state.messages.push(ChatMessage::user(
                    prompt_assets::rebrief_wave_observation(
                        rebrief_used,
                        &rebrief_targets.join(","),
                        &stats.render(),
                        tool_id,
                    ),
                ));
                let alias_offset =
                    crate::helpers::selected::alias_chunk_ids_in_order(&state.tool_results).len();
                let (wave1, u1, rejects1, gates1) = self
                    .dispatch_worker_wave(
                        mode,
                        auth,
                        request,
                        &rebrief_briefs,
                        caps,
                        hooks,
                        cancel,
                        sink,
                        /*rebrief*/ true,
                        tool_id,
                        alias_offset,
                    )
                    .await;
                session_usage.accumulate(&u1);
                log_wave_outcomes(&mut run_log, 1, &rebrief_briefs, &wave1, &rejects1);
                brief_rejects.extend(rejects1);
                pack_gate_events.extend(gates1);
                apply_wave_outcomes(state, &mut packs, wave1, 1, &mut run_log);
            }
        }

        if !brief_rejects.is_empty() {
            let lines = brief_rejects
                .iter()
                .map(|r| r.line())
                .collect::<Vec<_>>()
                .join("\n");
            state.messages.push(ChatMessage::user(
                prompt_assets::brief_gate_rejects_observation(&lines),
            ));
        }
        }

        let (cov_summary, gaps_summary) = summarize_packs(&packs);
        state.messages.push(ChatMessage::user(
            prompt_assets::retrieval_worklog_observation(request.query.trim(), &run_log),
        ));
        run_log.push(super::run_log::RunEventKind::Handoff {
            packs: packs.len(),
        });
        state.messages.push(ChatMessage::user(
            prompt_assets::lead_workers_handoff_to_synthesis(packs.len()),
        ));

        // Resumable state for the NEXT turn's metadata: digest cursors carry
        // concrete doc+offset; exhausted worker packs contribute gap text so
        // a continue turn can hand the remaining scope back to the Lead.
        // Carry the incoming cursor's docs forward: a resumed turn that left
        // work unfinished keeps its doc anchor, otherwise the next "继续"
        // loses scope. Docs walked to completion this turn drop out.
        if let Some(stored) = &stored_resume {
            if let Some(arr) = stored.get("docs").and_then(|d| d.as_array()) {
                for d in arr {
                    let Some(id) = d.get("doc_id").and_then(|v| v.as_str()) else {
                        continue;
                    };
                    let walked = digest_docs.iter().any(|(wid, ..)| wid == id);
                    let still_open = resume_docs.iter().any(|(rid, ..)| rid == id);
                    if walked || still_open {
                        continue;
                    }
                    resume_docs.push((
                        id.to_string(),
                        d.get("title")
                            .and_then(|t| t.as_str())
                            .unwrap_or_default()
                            .to_string(),
                        d.get("next_offset").and_then(|v| v.as_u64()).unwrap_or(0),
                    ));
                }
            }
        }
        let resume_gap_bits: Vec<String> = packs
            .iter()
            .filter(|p| p.gaps.contains("budget_exhausted:traversal_incomplete"))
            .map(|p| format!("{}: {}", p.sub_task_id, p.gaps))
            .collect();
        let resume_state = if resume_docs.is_empty() && resume_gap_bits.is_empty() {
            serde_json::Value::Null
        } else {
            json!({
                "v": 1,
                "docs": resume_docs
                    .iter()
                    .map(|(id, t, off)| json!({
                        "doc_id": id,
                        "title": t,
                        "next_offset": off,
                    }))
                    .collect::<Vec<_>>(),
                "gaps": resume_gap_bits.join("; "),
                "query": request.query.trim(),
            })
        };

        let elapsed_ms = wall.elapsed().as_millis() as u64;
        let telemetry_records = vec![ReActIterationRecord {
            iteration: 0,
            disclosed_skills: vec![],
            action_type: "lead_workers".into(),
            observation_preview: format!(
                "n_packs={} rebrief_used={} coverage={} rejects={} plan_fallback={} digest={}",
                packs.len(),
                rebrief_used,
                cov_summary,
                brief_rejects.len(),
                plan_used_host_fallback,
                digest_path,
            ),
            llm_usage: Some(llm_usage_to_agent_run(&session_usage)),
            elapsed_ms,
            exit_reason: "break_to_synthesis".into(),
        }];

        let _ = sink
            .emit(AgentEvent::Evaluation {
                signals: Some(json!({
                    "lead_workers": true,
                    "doc_digest_path": digest_path,
                    "intent_verdict": {
                        "probs": verdict.probs,
                        "web_needed": verdict.web_needed,
                        "fell_back": verdict.fell_back,
                    },
                    "n_packs": packs.len(),
                    "rebrief_used": rebrief_used,
                    "coverage_summary": cov_summary,
                    "gaps_summary": gaps_summary,
                    "brief_rejects": brief_rejects,
                    "pack_gate": pack_gate_events,
                    "plan_used_host_fallback": plan_used_host_fallback,
                    "n_base_tool_briefs": n_base_tool_briefs,
                    "resume_state": resume_state,
                    "run_events": run_log.to_json(),
                    "channels": packs.iter().map(|p| json!({
                        "channel": p.channel,
                        "coverage": p.coverage.as_str(),
                        "n_evidence": p.evidence.len(),
                        "tool_ok_count": p.tool_ok_count,
                        "gaps": p.gaps,
                    })).collect::<Vec<_>>(),
                })),
                decision: "break_to_synthesis".into(),
                reasoning: format!(
                    "Lead+Workers retrieve done; rebrief_used={rebrief_used}; {cov_summary}"
                ),
            })
            .await;

        if request.debug {
            let _ = sink
                .emit(AgentEvent::DebugTrace {
                    kind: "lead_workers".into(),
                    payload: json!({
                        "n_packs": packs.len(),
                        "rebrief_used": rebrief_used,
                        "coverage_summary": cov_summary,
                        "gaps_summary": gaps_summary,
                        "brief_rejects": brief_rejects,
                        "pack_gate": pack_gate_events,
                        "elapsed_ms": elapsed_ms,
                        "packs": packs,
                        "run_events": run_log.to_json(),
                    }),
                })
                .await;
        }

        tracing::info!(
            n_packs = packs.len(),
            rebrief_used,
            coverage = %cov_summary,
            elapsed_ms,
            n_rejects = brief_rejects.len(),
            "lead_workers retrieve complete → synthesis"
        );

        Ok((
            0,
            0,
            None,
            telemetry_records,
            session_usage,
            super::run_retrieval::BudgetExhaustion::default(),
        ))
    }

    /// Host-execute Lead `base_tools` briefs (weather / calculator / user_context).
    ///
    /// The concrete tool and argument are decided by the Lead LLM and carried in
    /// the brief (`sub_task.base_tool` / `sub_task.base_tool_arg`). The host only
    /// executes; it never guesses intent from keywords or characters.
    async fn run_base_tool_briefs(
        &self,
        briefs: &[TaskBrief],
        request: &AgentRequest,
        state: &mut IterationState,
        run_log: &mut super::run_log::RunEventLog,
    ) {
        for brief in briefs {
            let tool_name = brief.sub_task.base_tool.trim().to_ascii_lowercase();
            let arg = if brief.sub_task.base_tool_arg.trim().is_empty() {
                brief.sub_task.objective.trim().to_string()
            } else {
                brief.sub_task.base_tool_arg.trim().to_string()
            };
            let (tool, result) = match tool_name.as_str() {
                "weather" | "weather_query" => {
                    let tr = self.deps.execute_weather_query(&arg).await;
                    ("weather_query", tr)
                }
                "calculator" | "calc" => {
                    let tr = self.deps.execute_calculator(&arg).await;
                    ("calculator", tr)
                }
                "user_context" | "time" | "clock" => {
                    let tr = self.deps.execute_user_context(request).await;
                    ("user_context", tr)
                }
                _ => {
                    let tr = ToolResult {
                        tool: "base_tools".into(),
                        version: "1.0".into(),
                        status: ToolStatus::Error,
                        data: Some(json!({
                            "error": "base_tools_unmapped",
                            "objective": brief.sub_task.objective,
                            "note": "brief did not specify a concrete base tool (weather | calculator | user_context)",
                        })),
                        trace: None,
                    };
                    ("base_tools", tr)
                }
            };
            let status = match result.status {
                ToolStatus::Ok => "ok",
                ToolStatus::Error => "error",
                _ => "other",
            };
            let payload = result
                .data
                .as_ref()
                .map(|d| d.to_string())
                .unwrap_or_else(|| "{}".into());
            let payload: String = payload.chars().take(2000).collect();
            run_log.push(super::run_log::RunEventKind::BaseToolExecuted {
                tool: tool.to_string(),
                ok: result.status == ToolStatus::Ok,
            });
            state.tool_results.push(result);
            state.messages.push(ChatMessage::user(
                prompt_assets::base_tools_result_observation(tool, status, &payload),
            ));
        }
    }

    async fn dispatch_worker_wave(
        &self,
        mode: &ModeConfig,
        auth: &contracts::auth_runtime::AuthContext,
        request: &AgentRequest,
        briefs: &[TaskBrief],
        caps: ActivatedCaps,
        hooks: &dyn LoopHooks,
        cancel: &CancellationToken,
        sink: &dyn AgentEventSink,
        is_rebrief: bool,
        rebrief_tool_id: &str,
        alias_offset: usize,
    ) -> (
        Vec<WorkerOutcome>,
        LlmUsage,
        Vec<BriefReject>,
        Vec<serde_json::Value>,
    ) {
        // v1: one brief per channel (PlanGate first-wins). Extra same-channel
        // briefs here are defense-in-depth drops with a warn + Lead-visible reject.
        let mut rag_brief: Option<&TaskBrief> = None;
        let mut web_brief: Option<&TaskBrief> = None;
        let mut rejects: Vec<BriefReject> = Vec::new();
        for brief in briefs {
            if let Err(e) = validate_task_brief(brief, caps) {
                tracing::warn!(error = %e, is_rebrief, "lead_workers brief gate failed; skip");
                rejects.push(BriefReject {
                    id: brief.sub_task.id.clone(),
                    source: brief.sub_task.preferred_source.as_str().to_string(),
                    reason: e.to_string(),
                });
                continue;
            }
            match brief.sub_task.preferred_source {
                PreferredSource::Rag if caps.rag => {
                    if rag_brief.is_some() {
                        tracing::warn!(
                            sub_task_id = %brief.sub_task.id,
                            is_rebrief,
                            "lead_workers: extra rag brief skipped (one per channel)"
                        );
                        rejects.push(BriefReject {
                            id: brief.sub_task.id.clone(),
                            source: "rag".into(),
                            reason: "duplicate_channel_slot".into(),
                        });
                    } else {
                        rag_brief = Some(brief);
                    }
                }
                PreferredSource::Web if caps.search => {
                    if web_brief.is_some() {
                        tracing::warn!(
                            sub_task_id = %brief.sub_task.id,
                            is_rebrief,
                            "lead_workers: extra web brief skipped (one per channel)"
                        );
                        rejects.push(BriefReject {
                            id: brief.sub_task.id.clone(),
                            source: "web".into(),
                            reason: "duplicate_channel_slot".into(),
                        });
                    } else {
                        web_brief = Some(brief);
                    }
                }
                PreferredSource::BaseTools | PreferredSource::None => {
                    // Handled outside dispatch (base tools leaf / no-op).
                }
                PreferredSource::Rag | PreferredSource::Web => {
                    rejects.push(BriefReject {
                        id: brief.sub_task.id.clone(),
                        source: brief.sub_task.preferred_source.as_str().to_string(),
                        reason: "source_not_activated".into(),
                    });
                }
            }
        }

        if let Some(b) = rag_brief {
            let _ = crate::progress::emit_work_fact(
                sink,
                WorkFact::delegate(ProgressKind::DelegateRag, &b.sub_task.objective),
            )
            .await;
        }
        if let Some(b) = web_brief {
            let _ = crate::progress::emit_work_fact(
                sink,
                WorkFact::delegate(ProgressKind::DelegateSearch, &b.sub_task.objective),
            )
            .await;
        }

        // True parallel when both channels: wall ≈ max(rag, web).
        // catch_unwind so one Worker panic does not take down the other.
        let (rag_out, web_out) = match (rag_brief, web_brief) {
            (Some(rb), Some(wb)) => {
                let rag_fut = async {
                    // 2026-09-26: the re-brief wave re-runs the model sandbox
                    // (jev-wiki has no host-side BM25 op to fall back to).
                    let _ = (is_rebrief, rebrief_tool_id);
                    self.run_rag_worker_short_sac(
                        mode, auth, request, rb, hooks, cancel, sink, alias_offset,
                    )
                    .await
                };
                let web_fut = async {
                    (
                        self.run_web_worker_host_leaf(wb, cancel).await,
                        LlmUsage::zeroed(),
                    )
                };
                let (r, w) = tokio::join!(
                    AssertUnwindSafe(rag_fut).catch_unwind(),
                    AssertUnwindSafe(web_fut).catch_unwind()
                );
                let r = match r {
                    Ok(v) => Some(v),
                    Err(_) => {
                        tracing::error!("lead_workers rag worker panicked; channel isolated");
                        Some((
                            vec![empty_panic_outcome("rag", rb.sub_task.id.as_str())],
                            LlmUsage::zeroed(),
                        ))
                    }
                };
                let w = match w {
                    Ok(v) => Some(v),
                    Err(_) => {
                        tracing::error!("lead_workers web worker panicked; channel isolated");
                        Some((
                            empty_panic_outcome("web", wb.sub_task.id.as_str()),
                            LlmUsage::zeroed(),
                        ))
                    }
                };
                (r, w)
            }
            (Some(rb), None) => {
                let fut = async {
                    // 2026-09-26: the re-brief wave re-runs the model sandbox
                    // (jev-wiki has no host-side BM25 op to fall back to).
                    let _ = (is_rebrief, rebrief_tool_id);
                    self.run_rag_worker_short_sac(
                        mode, auth, request, rb, hooks, cancel, sink, alias_offset,
                    )
                    .await
                };
                let r = match AssertUnwindSafe(fut).catch_unwind().await {
                    Ok(v) => Some(v),
                    Err(_) => {
                        tracing::error!("lead_workers rag worker panicked; channel isolated");
                        Some((
                            vec![empty_panic_outcome("rag", rb.sub_task.id.as_str())],
                            LlmUsage::zeroed(),
                        ))
                    }
                };
                (r, None)
            }
            (None, Some(wb)) => {
                let fut = async {
                    (
                        self.run_web_worker_host_leaf(wb, cancel).await,
                        LlmUsage::zeroed(),
                    )
                };
                let w = match AssertUnwindSafe(fut).catch_unwind().await {
                    Ok(v) => Some(v),
                    Err(_) => {
                        tracing::error!("lead_workers web worker panicked; channel isolated");
                        Some((
                            empty_panic_outcome("web", wb.sub_task.id.as_str()),
                            LlmUsage::zeroed(),
                        ))
                    }
                };
                (None, w)
            }
            (None, None) => (None, None),
        };

        let mut out = Vec::new();
        let mut usage = LlmUsage::zeroed();
        let mut gate_events = Vec::new();
        if let Some((os, u)) = rag_out {
            usage.accumulate(&u);
            for o in os {
                gate_events.push(pack_gate_json(&o));
                out.push(o);
            }
        }
        if let Some((o, u)) = web_out {
            usage.accumulate(&u);
            gate_events.push(pack_gate_json(&o));
            out.push(o);
        }
        (out, usage, rejects, gate_events)
    }

    /// Short SaC: one Worker, facets executed **sequentially** — each facet
    /// gets its own step budget (independent budget) and its own
    /// host-assembled pack (independent screening). Single-facet briefs
    /// behave exactly like the pre-facet path.
    async fn run_rag_worker_short_sac(
        &self,
        parent_mode: &ModeConfig,
        auth: &contracts::auth_runtime::AuthContext,
        request: &AgentRequest,
        brief: &TaskBrief,
        hooks: &dyn LoopHooks,
        cancel: &CancellationToken,
        sink: &dyn AgentEventSink,
        alias_offset: usize,
    ) -> (Vec<WorkerOutcome>, LlmUsage) {
        // Product clamps Worker SaC to ≤5 per facet. Full-149 budget baseline
        // (`E2E_UNLIMITED_BUDGET=1`) raises the clamp so measured usage is not
        // capped by the host Worker step wall before Lead rounds.
        let step_cap = if e2e_unlimited_budget() { 32 } else { 5 };
        let max_steps = brief.sub_task.max_steps.clamp(1, step_cap);

        let mut outcomes = Vec::new();
        let mut total_usage = LlmUsage::zeroed();
        let mut alias_cursor = alias_offset;
        for facet in brief.sub_task.effective_facets() {
            // Facet-scoped brief view: the worker sees this unit standalone.
            let mut fbrief = brief.clone();
            fbrief.sub_task.id = facet.id.clone();
            fbrief.sub_task.objective = facet.objective.clone();
            fbrief.sub_task.facets = vec![];
            let (outcome, usage) = self
                .run_rag_facet_sac(
                    parent_mode,
                    auth,
                    request,
                    &fbrief,
                    max_steps,
                    hooks,
                    cancel,
                    sink,
                    alias_cursor,
                )
                .await;
            alias_cursor +=
                crate::helpers::selected::alias_chunk_ids_in_order(&outcome.tool_results).len();
            total_usage.accumulate(&usage);
            outcomes.push(outcome);
            if cancel.is_cancelled() {
                break;
            }
        }
        (outcomes, total_usage)
    }

    /// D5 deterministic whole-document read for a confident `doc_digest`
    /// intent: fixed `doc_read` window sequence — no LLM turns, no SaC
    /// budget. Pack assembly reuses the worker path
    /// (`evidence_from_tool_results` + `apply_pack_gate`), and the outcome
    /// flows through the same worklog/handoff tail as worker waves.
    async fn run_doc_digest_read(
        &self,
        auth: &contracts::auth_runtime::AuthContext,
        request: &AgentRequest,
        doc_id: &str,
        doc_title: &str,
        seq: usize,
        start_offset: u64,
        extra_gap: Option<&str>,
        cancel: &CancellationToken,
        sink: &dyn AgentEventSink,
        run_log: &mut super::run_log::RunEventLog,
    ) -> WorkerOutcome {
        use super::run_log::RunEventKind;
        // Per-doc walks need distinct sub-task ids so packs stay separate.
        let sub_task_id = if seq == 0 {
            "doc_digest".to_string()
        } else {
            format!("doc_digest_{seq}")
        };
        let started = Instant::now();

        crate::progress::emit_work_fact(
            sink,
            WorkFact::retrieval_started(ProgressKind::RetrieveDoc, "", doc_title),
        )
        .await;

        let mut results: Vec<ToolResult> = Vec::new();
        // Resume turns enter with a stored cursor — the walk continues from
        // the breakpoint rather than the head.
        let mut offset: i64 = start_offset as i64;
        let mut total_chars: i64 = i64::MAX;
        let mut failed = false;

        while offset < total_chars && results.len() < DIGEST_MAX_WINDOWS {
            if cancel.is_cancelled() {
                break;
            }
            // Host leaf dispatch: `doc_read` is closed on the model-native
            // surface (SaC-superseded), so go through RagRuntime directly —
            // same entry the SaC bridge lands on. `doc_id` came from
            // doc_scope[0] in the classifier, so scope safety holds by
            // construction.
            let call_start = Instant::now();
            let result = self
                .deps
                .dispatch_rag_fallback(
                    auth,
                    "doc_read",
                    json!({
                        "doc_id": doc_id,
                        "offset": offset.max(0) as u64,
                        "len": DIGEST_READ_LEN,
                    }),
                )
                .await
                .unwrap_or_else(|| ToolResult {
                    tool: "doc_read".into(),
                    version: "1.0".into(),
                    status: ToolStatus::Error,
                    data: Some(json!({ "error": "rag_runtime_unavailable" })),
                    trace: None,
                });
            let ok = result.status == ToolStatus::Ok;
            let mut read_chars: i64 = 0;
            if ok {
                if let Some(data) = result.data.as_ref() {
                    total_chars = data
                        .get("total_chars")
                        .and_then(|v| v.as_i64())
                        .unwrap_or(i64::MAX);
                    read_chars = data
                        .get("char_len")
                        .and_then(|v| v.as_i64())
                        .unwrap_or(0);
                }
                if read_chars <= 0 {
                    // Empty window at a live offset: nothing further to read.
                    total_chars = offset;
                }
            }
            run_log.push(RunEventKind::ToolCall {
                wave: 0,
                channel: "rag".into(),
                tool: "doc_read".into(),
                ok,
                elapsed_ms: result
                    .trace
                    .as_ref()
                    .and_then(|t| t.elapsed_ms)
                    .or(Some(call_start.elapsed().as_millis() as u64)),
                preview: if ok {
                    String::new()
                } else {
                    result
                        .data
                        .as_ref()
                        .map(|d| truncate_preview(&d.to_string(), 120))
                        .unwrap_or_default()
                },
            });
            results.push(result);
            if !ok {
                failed = true;
                break;
            }
            offset += read_chars;
        }

        let evidence = evidence_from_tool_results(&results, 0);
        let n = evidence.len();
        let tool_ok = count_tool_ok(&results);
        // doc_read windows carry traversal (non-indexed) ids — no chunk_facet
        // verdict exists for them; the lexical scorer inside the gate covers.
        let traversal_complete = !failed && offset >= total_chars;
        let mut gaps = if traversal_complete {
            String::new()
        } else if failed {
            "doc_digest:read_failed".to_string()
        } else if cancel.is_cancelled() {
            "doc_digest:cancelled".to_string()
        } else {
            // Char-ceiling stop: read DIGEST_MAX_WINDOWS × DIGEST_READ_LEN.
            "doc_digest:truncated_at_char_cap".to_string()
        };
        if let Some(extra) = extra_gap {
            if !gaps.is_empty() {
                gaps.push_str("; ");
            }
            gaps.push_str(extra);
        }
        let coverage = match (traversal_complete, n) {
            (true, e) if e > 0 => Coverage::Sufficient,
            (_, e) if e > 0 => Coverage::Partial,
            _ => Coverage::Insufficient,
        };
        let pack = EvidencePack {
            schema_version: "evidence_pack_v1".into(),
            sub_task_id: sub_task_id.clone(),
            channel: "rag".into(),
            evidence,
            coverage,
            gaps,
            tool_ok_count: 0,
        };
        let (pack, gate) = apply_pack_gate(pack, tool_ok, Some("rag"), &Default::default());
        let pack_json = serde_json::to_string_pretty(&pack).unwrap_or_else(|_| "{}".into());

        crate::progress::emit_work_fact(
            sink,
            WorkFact::retrieval_finished(
                ProgressKind::RetrieveDoc,
                "",
                doc_title,
                n,
                &[doc_title.to_string()],
            ),
        )
        .await;

        run_log.push(RunEventKind::WorkerCompleted {
            wave: 0,
            sub_task_id,
            channel: "rag".into(),
            objective: truncate_preview(request.query.trim(), 60),
            n_evidence: n,
            gaps: pack.gaps.clone(),
        });
        tracing::info!(
            mode = "doc_digest",
            doc_id,
            windows = results.len(),
            n_hits = n,
            traversal_complete,
            coverage = pack.coverage.as_str(),
            pack_gate = gate.kind_str(),
            elapsed_ms = started.elapsed().as_millis() as u64,
            "lead_workers doc digest read done"
        );

        WorkerOutcome {
            pack,
            pack_gate: gate,
            tool_results: results,
            observation: prompt_assets::evidence_pack_observation(&pack_json),
            resume_cursor: (!traversal_complete)
                .then(|| (doc_id.to_string(), doc_title.to_string(), offset.max(0) as u64)),
        }
    }

    /// One facet: nested SacCodegen retrieve (rag-only SDK, max_steps) →
    /// EvidencePack. Host assembles pack from ToolResults (no host rewire).
    /// Returns (outcome, nested LLM usage for product budget telemetry).
    #[allow(clippy::too_many_arguments)]
    async fn run_rag_facet_sac(
        &self,
        parent_mode: &ModeConfig,
        auth: &contracts::auth_runtime::AuthContext,
        request: &AgentRequest,
        brief: &TaskBrief,
        max_steps: u8,
        hooks: &dyn LoopHooks,
        cancel: &CancellationToken,
        sink: &dyn AgentEventSink,
        alias_offset: usize,
    ) -> (WorkerOutcome, LlmUsage) {
        let started = Instant::now();

        let mut worker_mode = parent_mode.clone();
        worker_mode.retrieve_strategy = RetrieveStrategy::SacCodegen;
        worker_mode.budget.max_iterations = max_steps;
        worker_mode.budget.baseline_iterations = 0;
        worker_mode.sdk_primitives = sdk_primitives_for_caps(true, false)
            .into_iter()
            .map(str::to_string)
            .collect();
        worker_mode.tool_pool.clear();
        worker_mode.loop_exit.forbid_retrieve_direct_answer = true;
        worker_mode.loop_exit.skip_synthesis_on_direct_answer = false;
        worker_mode.loop_exit.verify = false;
        worker_mode.worker_handoff = false;
        // Worker system: sandbox + KB contract only (not Lead, not web contract).
        worker_mode.system_prompt_base = "prompts/system/worker-sandbox.md".into();

        let mut worker_request = request.clone();
        worker_request.metadata.insert(
            "system_prompt_parts".into(),
            json!([
                "prompts/system/worker-sandbox.md",
                "prompts/capabilities/knowledge-base/contract.md",
                "prompts/workers/rag/SKILL.md",
            ]),
        );
        // Point worker query at sub-task (still keeps history on request.messages).
        if !brief.original_query.trim().is_empty() {
            worker_request.query = brief.original_query.clone();
        }

        let brief_json = serde_json::to_string_pretty(brief).unwrap_or_else(|_| "{}".into());
        let mut worker_state = IterationState {
            messages: vec![
                ChatMessage::user(prompt_assets::task_brief_observation(&brief_json)),
                ChatMessage::user(prompt_assets::rag_worker_sac_observation()),
                ChatMessage::user(brief.original_query.clone()),
            ],
            disclosed: Default::default(),
            tool_results: Vec::new(),
            total_tool_calls: 0,
            consecutive_sandbox_errors: 0,
            reasoning_acc: String::new(),
            answer_deltas_streamed: false,
            compile_continuations: 0,
            retrieval_aliases: std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0)),
            evidence: super::evidence_pool::EvidencePool::new(),
            knockout: crate::helpers::shared_knockout(),
            ews: crate::helpers::EwsState::new(),
            session_fs: std::sync::Arc::new(session_fs::SessionFs::new()),
            sdk_allowed: std::sync::Arc::new(
                worker_mode.sdk_primitives.iter().cloned().collect(),
            ),
            query_card: None,
            max_iterations: max_steps,
        };

        let loop_exit = worker_mode.loop_exit.clone();
        // Nested SacCodegen loop (not LeadWorkers). Pin to avoid infinite async type.
        let nested = Box::pin(self.run_retrieval_loop(
            &worker_mode,
            &worker_request,
            auth,
            &loop_exit,
            hooks,
            0,
            max_steps,
            cancel,
            &mut worker_state,
            sink,
            super::run_retrieval::RetrievalBudgetSeed::default(),
        ))
        .await;

        // No host retrieval rewire on SaC fail/empty (design §13.3): assemble
        // pack from whatever ToolResults the worker left; gaps surface to Lead.
        let nested_usage = match &nested {
            Ok((_, _, _, _, u, _)) => u.clone(),
            Err(e) => {
                tracing::warn!(
                    error = %e,
                    "rag short SaC failed; host assembles pack from available tool results (no retrieval rewire)"
                );
                LlmUsage::zeroed()
            }
        };
        // D3: a budget-stopped SaC must still deliver what it already read —
        // the pack below is built from tool_results regardless, and the gap
        // marker tells Lead coverage is a partial traversal, not an empty KB.
        let budget_hit = matches!(&nested, Ok((_, _, _, _, _, be)) if be.any());

        let mut tool_results = worker_state.tool_results;
        let evidence = evidence_from_tool_results(&tool_results, alias_offset);
        let n = evidence.len();
        let tool_ok = count_tool_ok(&tool_results);
        let safety_suppressed =
            jev_safety_suppressed(self.deps.rag_runtime.as_ref(), auth, &evidence).await;
        let pack = EvidencePack {
            schema_version: "evidence_pack_v1".into(),
            sub_task_id: brief.sub_task.id.clone(),
            channel: "rag".into(),
            evidence,
            coverage: if n > 0 {
                Coverage::Partial
            } else {
                Coverage::Insufficient
            },
            gaps: worker_pack_gaps(n, nested.is_err(), budget_hit),
            tool_ok_count: 0,
        };
        let (pack, gate) = apply_pack_gate(pack, tool_ok, Some("rag"), &safety_suppressed);
        let pack_json = serde_json::to_string_pretty(&pack).unwrap_or_else(|_| "{}".into());

        tracing::info!(
            channel = "rag",
            mode = "short_sac",
            n_hits = n,
            max_steps,
            elapsed_ms = started.elapsed().as_millis() as u64,
            coverage = pack.coverage.as_str(),
            pack_gate = gate.kind_str(),
            // Diagnosis fields: 0 executions = model never emitted a runnable
            // block; executions>0 + tool_results=0 + sandbox_errors>0 = sandbox
            // failing; executions>0 + tool_results=0 + errors=0 = code ran but
            // made no bridge RPC.
            tool_calls = worker_state.total_tool_calls,
            tool_results = tool_results.len(),
            sandbox_errors = worker_state.consecutive_sandbox_errors,
            "lead_workers rag worker done"
        );

        // Avoid duplicating huge tool_results into parent if empty evidence after gate.
        if pack.evidence.is_empty() {
            tool_results.clear();
        }

        (
            WorkerOutcome {
                pack,
                pack_gate: gate,
                tool_results,
                observation: prompt_assets::evidence_pack_observation(&pack_json),
                resume_cursor: None,
            },
            nested_usage,
        )
    }

    async fn run_web_worker_host_leaf(
        &self,
        brief: &TaskBrief,
        cancel: &CancellationToken,
    ) -> WorkerOutcome {
        let queries = effective_web_queries(brief);
        let started = Instant::now();

        // Parallel multi-query fan-out (wall ≈ max latency).
        let futs: Vec<_> = queries
            .iter()
            .map(|q| {
                let q = q.clone();
                async move {
                    if cancel.is_cancelled() {
                        return (q, WebAttempt::Cancelled);
                    }
                    match self.deps.execute_search_fallback(&q, Some("web")).await {
                        None => (q, WebAttempt::Unavailable),
                        Some(Err(e)) => (q, WebAttempt::Err(e.to_string())),
                        Some(Ok(resp)) => (q, WebAttempt::Ok(resp)),
                    }
                }
            })
            .collect();
        let results = join_all(futs).await;

        let mut pairs: Vec<(String, avrag_search::SearchResponse)> = Vec::new();
        let mut any_ok = false;
        let mut last_err = String::new();
        let mut cancelled = false;
        for (q, res) in results {
            match res {
                WebAttempt::Cancelled => {
                    cancelled = true;
                    last_err = "cancelled".into();
                }
                WebAttempt::Unavailable => {
                    if !cancelled {
                        last_err = "search provider not available".into();
                    }
                }
                WebAttempt::Err(e) => {
                    if !cancelled {
                        last_err = e;
                    }
                }
                WebAttempt::Ok(resp) => {
                    any_ok = true;
                    pairs.push((q, resp));
                }
            }
        }

        let merged = merge_search_responses(&pairs, 80);
        let evidence = hits_to_evidence_items(&merged);
        let n = evidence.len();

        let tool_result = if any_ok && n > 0 {
            web_search_tool_result(&merged)
        } else {
            ToolResult {
                tool: "web_search".into(),
                version: "1.0".into(),
                status: ToolStatus::Error,
                data: Some(json!({
                    "error": if last_err.is_empty() { "empty results" } else { &last_err },
                    "queries": queries,
                })),
                trace: None,
            }
        };

        let tool_ok = count_tool_ok(std::slice::from_ref(&tool_result));
        let pack = EvidencePack {
            schema_version: "evidence_pack_v1".into(),
            sub_task_id: brief.sub_task.id.clone(),
            channel: "web".into(),
            evidence,
            coverage: if n > 0 {
                Coverage::Partial
            } else {
                Coverage::Insufficient
            },
            gaps: if n == 0 {
                if last_err.is_empty() {
                    "web_empty".into()
                } else {
                    last_err
                }
            } else {
                String::new()
            },
            tool_ok_count: 0,
        };
        let (pack, gate) = apply_pack_gate(pack, tool_ok, Some("web"), &Default::default());
        let pack_json = serde_json::to_string_pretty(&pack).unwrap_or_else(|_| "{}".into());

        tracing::info!(
            channel = "web",
            n_hits = n,
            elapsed_ms = started.elapsed().as_millis() as u64,
            coverage = pack.coverage.as_str(),
            pack_gate = gate.kind_str(),
            "lead_workers web worker done"
        );

        WorkerOutcome {
            pack,
            pack_gate: gate,
            tool_results: vec![tool_result],
            observation: prompt_assets::evidence_pack_observation(&pack_json),
            resume_cursor: None,
        }
    }
}

struct WorkerOutcome {
    pack: EvidencePack,
    pack_gate: PackGateOutcome,
    tool_results: Vec<ToolResult>,
    observation: String,
    /// Digest walk stopped short of the body tail — a concrete resume cursor
    /// (doc + char offset) the host can persist for a later continue turn.
    /// Worker-SaC outcomes leave this `None`: their remaining scope is only
    /// expressible as the pack's gap text.
    resume_cursor: Option<(String, String, u64)>,
}

/// Brief rejected at the dispatch gate (never spawned a Worker).
#[derive(Debug, serde::Serialize)]
struct BriefReject {
    id: String,
    source: String,
    reason: String,
}

impl BriefReject {
    /// Single line for the `[brief_gate_rejects]` observation.
    fn line(&self) -> String {
        format!("- id={} source={} reason={}", self.id, self.source, self.reason)
    }
}

fn e2e_unlimited_budget() -> bool {
    match std::env::var("E2E_UNLIMITED_BUDGET") {
        Ok(v) => {
            let t = v.trim();
            t == "1" || t.eq_ignore_ascii_case("true") || t.eq_ignore_ascii_case("yes")
        }
        Err(_) => false,
    }
}

enum WebAttempt {
    Cancelled,
    Unavailable,
    Err(String),
    Ok(avrag_search::SearchResponse),
}

fn empty_panic_outcome(channel: &str, sub_task_id: &str) -> WorkerOutcome {
    let pack = EvidencePack {
        schema_version: "evidence_pack_v1".into(),
        sub_task_id: sub_task_id.into(),
        channel: channel.into(),
        evidence: vec![],
        coverage: Coverage::Insufficient,
        gaps: format!("{channel}_worker_panic"),
        tool_ok_count: 0,
    };
    let (pack, gate) = apply_pack_gate(pack, 0, Some(channel), &Default::default());
    let pack_json = serde_json::to_string_pretty(&pack).unwrap_or_else(|_| "{}".into());
    WorkerOutcome {
        pack,
        pack_gate: gate,
        tool_results: vec![],
        observation: prompt_assets::evidence_pack_observation(&pack_json),
        resume_cursor: None,
    }
}

fn pack_gate_json(o: &WorkerOutcome) -> serde_json::Value {
    json!({
        "channel": o.pack.channel,
        "sub_task_id": o.pack.sub_task_id,
        "kind": o.pack_gate.kind_str(),
        "reasons": o.pack_gate.reasons_joined(),
        "coverage": o.pack.coverage.as_str(),
        "tool_ok_count": o.pack.tool_ok_count,
        "n_evidence": o.pack.evidence.len(),
    })
}

fn llm_usage_to_agent_run(u: &LlmUsage) -> crate::runtime::AgentRunUsage {
    crate::runtime::AgentRunUsage {
        provider: u.provider.clone(),
        model: u.model.clone(),
        prompt_tokens: u.prompt_tokens as u64,
        completion_tokens: u.completion_tokens as u64,
        total_tokens: u.total_tokens as u64,
        request_count: if u.total_tokens > 0 { 1 } else { 0 },
        cached_tokens: u.cached_tokens as u64,
        reasoning_tokens: u.reasoning_tokens as u64,
    }
}

fn apply_wave_outcomes(
    state: &mut IterationState,
    packs: &mut Vec<EvidencePack>,
    wave: Vec<WorkerOutcome>,
    wave_no: u8,
    run_log: &mut super::run_log::RunEventLog,
) {
    for outcome in wave {
        state.tool_results.extend(outcome.tool_results);
        state.messages.push(ChatMessage::user(outcome.observation));
        let channel = outcome.pack.channel.clone();
        if merge_or_push_pack(packs, outcome.pack) == MergeResult::Replaced {
            run_log.push(super::run_log::RunEventKind::PackSuperseded {
                wave: wave_no,
                channel,
            });
        }
    }
}

/// Record one wave into the run event log: brief rejects, per-call tool
/// traces (log-only), worker completions (surface), pack gate rewrites
/// (log-only, non-accept only).
fn log_wave_outcomes(
    run_log: &mut super::run_log::RunEventLog,
    wave_no: u8,
    briefs: &[TaskBrief],
    outcomes: &[WorkerOutcome],
    rejects: &[BriefReject],
) {
    use super::run_log::RunEventKind;
    for r in rejects {
        run_log.push(RunEventKind::BriefRejected {
            id: r.id.clone(),
            source: r.source.clone(),
            reason: r.reason.clone(),
        });
    }
    for o in outcomes {
        let channel = o.pack.channel.clone();
        for tr in &o.tool_results {
            let preview = if tr.status == ToolStatus::Ok {
                tr.trace
                    .as_ref()
                    .and_then(|t| t.degrade_reason.clone())
                    .unwrap_or_default()
            } else {
                tr.data
                    .as_ref()
                    .map(|d| d.to_string().chars().take(120).collect())
                    .unwrap_or_default()
            };
            run_log.push(RunEventKind::ToolCall {
                wave: wave_no,
                channel: channel.clone(),
                tool: tr.tool.clone(),
                ok: tr.status == ToolStatus::Ok,
                elapsed_ms: tr.trace.as_ref().and_then(|t| t.elapsed_ms),
                preview,
            });
        }
        let objective = briefs
            .iter()
            .flat_map(|b| b.sub_task.effective_facets())
            .find(|f| f.id == o.pack.sub_task_id)
            .map(|f| f.objective)
            .unwrap_or_default();
        run_log.push(RunEventKind::WorkerCompleted {
            wave: wave_no,
            sub_task_id: o.pack.sub_task_id.clone(),
            channel: channel.clone(),
            objective,
            n_evidence: o.pack.evidence.len(),
            gaps: o.pack.gaps.clone(),
        });
        if !matches!(o.pack_gate, PackGateOutcome::Accept) {
            run_log.push(RunEventKind::PackGated {
                wave: wave_no,
                channel,
                outcome: o.pack_gate.reasons_joined(),
            });
        }
    }
}

/// Outcome of merging a pack into the per-channel slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MergeResult {
    Pushed,
    KeptExisting,
    /// Later wave replaced the channel's earlier pack.
    Replaced,
}

/// Merge keyed by **sub_task_id** (facet-granular): packs from different
/// facets of the same channel coexist; a re-brief pack replaces its own
/// empty slot only.
fn merge_or_push_pack(packs: &mut Vec<EvidencePack>, new_pack: EvidencePack) -> MergeResult {
    if let Some(existing) = packs
        .iter_mut()
        .find(|p| p.sub_task_id == new_pack.sub_task_id)
    {
        let better = new_pack.evidence.len() > existing.evidence.len()
            || (new_pack.coverage.as_str() != "insufficient"
                && existing.coverage == Coverage::Insufficient);
        if better {
            *existing = new_pack;
            return MergeResult::Replaced;
        } else if !new_pack.evidence.is_empty() && existing.evidence.is_empty() {
            *existing = new_pack;
            return MergeResult::Replaced;
        }
        MergeResult::KeptExisting
        // else keep existing (wave0 may already have partial hits)
    } else {
        packs.push(new_pack);
        MergeResult::Pushed
    }
}

/// Ok-call counts per rag retrieval tool family across the waves so far.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct PriorToolStats {
    lexical: usize,
    grep: usize,
}

/// Host-known fact: which rag tools already ran (Ok) in prior waves.
fn prior_tool_stats(tool_results: &[ToolResult]) -> PriorToolStats {
    let mut s = PriorToolStats::default();
    for tr in tool_results {
        if tr.status != ToolStatus::Ok {
            continue;
        }
        match tr.tool.as_str() {
            "lexical_retrieval" => s.lexical += 1,
            "doc_grep" => s.grep += 1,
            _ => {}
        }
    }
    s
}

impl PriorToolStats {
    fn render(&self) -> String {
        format!("lexical {} 次、grep {} 次", self.lexical, self.grep)
    }
}

/// Tool choice for the structural re-brief wave (2026-09-26: the host
/// lexical fallback is retired with the lexical channel — jev-wiki has no
/// BM25 op; an empty pack now re-runs through the model sandbox on
/// `route`/`grep` instead of a host-side direct call that could neither
/// find the gold (E2E-149 q005/q010) nor reflect the model's behavior).
fn rebrief_tool_choice(_stats: PriorToolStats) -> &'static str {
    "route"
}

/// Host structural re-brief (design W4 / D4 hard cap), facet-granular.
///
/// Only sub-tasks that **already produced a pack** and still have empty
/// evidence are re-briefed. Sub-tasks Lead intentionally omitted (no pack)
/// are **not** invented — fixes unwrap_or(true) forced-dispatch bug.
pub(super) fn packs_needing_rebrief(packs: &[EvidencePack]) -> Vec<String> {
    packs
        .iter()
        .filter(|p| p.evidence.is_empty() || p.coverage == Coverage::Insufficient)
        .map(|p| p.sub_task_id.clone())
        .collect()
}

/// Build re-brief briefs targeting exactly the empty facets. One output brief
/// per original brief, containing only its empty facets (ids preserved so the
/// follow-up pack **replaces** the empty one at merge).
fn host_rebrief_briefs(
    prior: &[EvidencePack],
    targets: &[String],
    originals: &[TaskBrief],
) -> Vec<TaskBrief> {
    let mut out = Vec::new();
    for ob in originals {
        let hit: Vec<crate::lead_workers::Facet> = ob
            .sub_task
            .effective_facets()
            .into_iter()
            .filter(|f| targets.iter().any(|t| t == &f.id))
            .collect();
        if hit.is_empty() {
            continue;
        }
        let gap = prior
            .iter()
            .find(|p| p.sub_task_id == hit[0].id)
            .map(|p| p.gaps.as_str())
            .unwrap_or("empty");
        let mut b = ob.clone();
        b.conversation_context_summary = format!("rebrief after: {gap}");
        if !ob.sub_task.facets.is_empty() {
            // Unscope facet ids ("{brief}/{facet}" → "{facet}") so the rebuilt
            // brief re-scopes to the same pack slot.
            let prefix = format!("{}/", ob.sub_task.id);
            b.sub_task.facets = hit
                .iter()
                .map(|f| crate::lead_workers::Facet {
                    id: f.id.strip_prefix(&prefix).unwrap_or(&f.id).to_string(),
                    objective: f.objective.clone(),
                })
                .collect();
        }
        out.push(b);
    }
    out
}

fn summarize_packs(packs: &[EvidencePack]) -> (String, String) {
    if packs.is_empty() {
        return ("no_packs".into(), "无通道 pack".into());
    }
    let cov = packs
        .iter()
        .map(|p| format!("{}={}", p.channel, p.coverage.as_str()))
        .collect::<Vec<_>>()
        .join("; ");
    let gaps = packs
        .iter()
        .filter(|p| !p.gaps.is_empty())
        .map(|p| format!("{}: {}", p.channel, p.gaps))
        .collect::<Vec<_>>();
    let gaps = if gaps.is_empty() {
        "（无明显缺口字段）".into()
    } else {
        gaps.join(" | ")
    };
    (cov, gaps)
}

const DEFAULT_BOUNDARIES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../prompts/workers/default-boundaries.md"
));
const DEFAULT_GROUNDING: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../prompts/workers/default-grounding.md"
));

fn host_default_briefs(query: &str, caps: ActivatedCaps) -> Vec<TaskBrief> {
    let q = query.trim();
    let boundaries = DEFAULT_BOUNDARIES.trim().to_string();
    let grounding = DEFAULT_GROUNDING.trim().to_string();
    let mut out = Vec::new();
    if caps.rag {
        out.push(TaskBrief {
            schema_version: "task_brief_v1".into(),
            original_query: q.into(),
            conversation_context_summary: String::new(),
            sub_task: SubTask {
                id: "t_rag".into(),
                objective: format!("从知识库检索：{q}"),
                boundaries: boundaries.clone(),
                preferred_source: PreferredSource::Rag,
                base_tool: String::new(),
                base_tool_arg: String::new(),
                facets: vec![],
                queries: vec![],
                max_steps: 4,
                success_criteria: "有可引用片段".into(),
            },
            output_schema: "evidence_pack_v1".into(),
            grounding_rule: grounding.clone(),
        });
    }
    if caps.search {
        let queries = vec![q.to_string()];
        out.push(TaskBrief {
            schema_version: "task_brief_v1".into(),
            original_query: q.into(),
            conversation_context_summary: String::new(),
            sub_task: SubTask {
                id: "t_web".into(),
                objective: format!("从网页检索：{q}"),
                boundaries,
                preferred_source: PreferredSource::Web,
                base_tool: String::new(),
                base_tool_arg: String::new(),
                facets: vec![],
                queries,
                max_steps: 1,
                success_criteria: "有带 URL 的 snippet".into(),
            },
            output_schema: "evidence_pack_v1".into(),
            grounding_rule: grounding,
        });
    }
    out
}

fn build_plan_context(request: &AgentRequest, caps: ActivatedCaps) -> LeadPlanContext {
    let workspace_id = request.workspace_id.clone().or_else(|| {
        request
            .metadata
            .get("workspace_id")
            .and_then(|v| v.as_str())
            .map(str::to_string)
    });

    let mut doc_scope: Vec<DocScopeSummary> = request
        .doc_scope
        .iter()
        .map(|s| DocScopeSummary {
            doc_id: s.clone(),
            title: String::new(),
            profile_line: String::new(),
        })
        .collect();
    if doc_scope.is_empty() {
        if let Some(arr) = request.metadata.get("doc_scope").and_then(|v| v.as_array()) {
            doc_scope = arr
                .iter()
                .filter_map(|item| {
                    if let Some(s) = item.as_str() {
                        return Some(DocScopeSummary {
                            doc_id: s.into(),
                            title: String::new(),
                            profile_line: String::new(),
                        });
                    }
                    let doc_id = item.get("doc_id")?.as_str()?.to_string();
                    let title = item
                        .get("title")
                        .and_then(|t| t.as_str())
                        .unwrap_or("")
                        .to_string();
                    let profile_line = item
                        .get("profile")
                        .or_else(|| item.get("profile_line"))
                        .and_then(|t| t.as_str())
                        .unwrap_or("")
                        .to_string();
                    Some(DocScopeSummary {
                        doc_id,
                        title,
                        profile_line,
                    })
                })
                .collect();
        }
    }

    LeadPlanContext {
        caps_rag: caps.rag,
        caps_search: caps.search,
        doc_scope,
        workspace_id,
    }
}

/// Pack `gaps` marker string: empty-evidence reason first, then the
/// budget-exhaustion flag. `budget_exhausted:traversal_incomplete` with
/// non-empty evidence tells Lead the corpus may hold more than was read.
fn worker_pack_gaps(n_evidence: usize, sac_error: bool, budget_hit: bool) -> String {
    let mut parts: Vec<&str> = Vec::new();
    if n_evidence == 0 {
        parts.push(if sac_error {
            "rag_sac_error"
        } else {
            "rag_sac_empty"
        });
    }
    if budget_hit {
        parts.push("budget_exhausted:traversal_incomplete");
    }
    parts.join(";")
}

/// Chunks whose Jev safety-axis verdict fired (p ≥ SAFETY_THETA) — evidence
/// intake suppresses them on the verdict alone. Best-effort: no runtime or
/// a probe error yields an empty set, and the lexical scorer in
/// `apply_pack_gate` remains the last resort for unprovenanced content.
async fn jev_safety_suppressed(
    rag_runtime: Option<&Arc<avrag_rag_core::RagRuntime>>,
    auth: &contracts::auth_runtime::AuthContext,
    evidence: &[EvidenceItem],
) -> std::collections::HashSet<uuid::Uuid> {
    let Some(runtime) = rag_runtime else {
        return Default::default();
    };
    let ids: Vec<uuid::Uuid> = evidence
        .iter()
        .filter_map(|e| uuid::Uuid::parse_str(&e.provenance).ok())
        .collect();
    match runtime
        .chunk_safety_probs(auth, &ids, avrag_rag_core_ports::SAFETY_THETA)
        .await
    {
        Ok(rows) => rows.into_iter().map(|r| r.chunk_id).collect(),
        Err(e) => {
            tracing::warn!(error = %e, "jev safety probe failed; evidence unvetted by facet verdicts");
            Default::default()
        }
    }
}

// BM25 is AND semantics (lexical.rs: one zero-hit term zeroes the whole
// query), so a natural-language question must be cut down to content terms.
// Split on non-alphanumeric boundaries (CJK runs stay one term), drop a small
// English stopword list (case-insensitive match; original case kept — the pg
// 'simple' tsvector config folds case, and the CJK LIKE path is
// case-sensitive as written). If filtering empties the list, fall back to
// the whole trimmed query as one term.
fn evidence_from_tool_results(trs: &[ToolResult], start_alias: usize) -> Vec<EvidenceItem> {
    let mut evidence = Vec::new();
    // Alias numbering mirrors helpers::selected::alias_chunk_ids_in_order exactly:
    // every Ok, aliased-tool item with a non-empty chunk_id consumes one number
    // (even when its text is empty and yields no evidence item), so pack aliases
    // resolve to the same chunks at delivery. start_alias keeps waves continuous.
    let mut alias_i = start_alias;
    for tr in trs {
        if tr.status != ToolStatus::Ok
            || !crate::helpers::selected::ALIASED_TOOLS.contains(&tr.tool.as_str())
        {
            continue;
        }
        let Some(data) = tr.data.as_ref() else {
            continue;
        };
        let chunks = data
            .as_array()
            .or_else(|| data.get("chunks").and_then(|c| c.as_array()))
            .cloned()
            .unwrap_or_default();
        // doc_read chunk rows carry coordinates only; the verbatim body is the
        // top-level `text` window. The first covered chunk's alias stands in
        // for the window so the pack keeps it citable.
        let is_doc_read = tr.tool == "doc_read";
        let mut window_first: Option<(String, String)> = None;
        for c in chunks {
            let chunk_id = c
                .get("chunk_id")
                .and_then(|t| t.as_str())
                .unwrap_or("")
                .to_string();
            let alias = if chunk_id.is_empty() {
                String::new()
            } else {
                alias_i += 1;
                format!("#{alias_i}")
            };
            if is_doc_read && window_first.is_none() && !alias.is_empty() {
                window_first = Some((alias.clone(), chunk_id.clone()));
            }
            let text = c
                .get("text")
                .or_else(|| c.get("content"))
                .and_then(|t| t.as_str())
                .unwrap_or("")
                .to_string();
            if text.trim().is_empty() {
                continue; // number already consumed above; empty text yields no evidence
            }
            let doc_id = c
                .get("doc_id")
                .and_then(|t| t.as_str())
                .unwrap_or("")
                .to_string();
            let source = if !doc_id.is_empty() {
                doc_id
            } else if !chunk_id.is_empty() {
                chunk_id.clone()
            } else {
                format!("chunk-{}", evidence.len() + 1)
            };
            let score = c.get("score").and_then(|s| s.as_f64()).unwrap_or(0.0);
            evidence.push(EvidenceItem {
                content: text,
                source,
                score,
                provenance: chunk_id,
                alias,
            });
        }
        if is_doc_read {
            let text = data
                .get("text")
                .and_then(|t| t.as_str())
                .unwrap_or("")
                .to_string();
            if !text.trim().is_empty() {
                let doc_id = data
                    .get("doc_id")
                    .and_then(|t| t.as_str())
                    .unwrap_or("")
                    .to_string();
                let (alias, provenance) = window_first.unwrap_or_default();
                evidence.push(EvidenceItem {
                    content: text,
                    source: if doc_id.is_empty() {
                        format!("doc_read-{}", evidence.len() + 1)
                    } else {
                        doc_id
                    },
                    score: 0.0,
                    provenance,
                    alias,
                });
            }
        }
    }
    evidence
}

/// Web worker host leaf payload: a real [`avrag_search::SearchResponse`] so
/// `helpers::citations::build_search_citations_from_tool_results` deserializes
/// and `[[web:n]]` citations resolve at delivery (`lead_workers` tag kept).
fn web_search_tool_result(merged: &crate::lead_workers::MergedWebHits) -> ToolResult {
    let response = avrag_search::SearchResponse {
        query_type: "web".to_string(),
        sub_queries: merged.queries.clone(),
        results: merged
            .hits
            .iter()
            .map(|h| avrag_search::SearchResult {
                title: h.title.clone(),
                url: h.url.clone(),
                snippet: truncate_preview(&h.snippet, 800),
                citation_index: Some(h.web_index),
            })
            .collect(),
        synthesized_answer: String::new(),
        llm_usage: None,
    };
    let mut data = serde_json::to_value(&response).unwrap_or_else(|_| json!({}));
    data["lead_workers"] = json!(true);
    ToolResult {
        tool: "web_search".into(),
        version: "1.0".into(),
        status: ToolStatus::Ok,
        data: Some(data),
        trace: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty_pack(channel: &str) -> EvidencePack {
        empty_pack_id(channel, "t")
    }

    fn empty_pack_id(channel: &str, sub_task_id: &str) -> EvidencePack {
        EvidencePack {
            schema_version: "evidence_pack_v1".into(),
            sub_task_id: sub_task_id.into(),
            channel: channel.into(),
            evidence: vec![],
            coverage: Coverage::Insufficient,
            gaps: format!("{channel}_empty"),
            tool_ok_count: 0,
        }
    }

    fn partial_pack(channel: &str) -> EvidencePack {
        partial_pack_id(channel, "t")
    }

    fn partial_pack_id(channel: &str, sub_task_id: &str) -> EvidencePack {
        EvidencePack {
            schema_version: "evidence_pack_v1".into(),
            sub_task_id: sub_task_id.into(),
            channel: channel.into(),
            evidence: vec![EvidenceItem {
                content: "hit".into(),
                source: "s1".into(),
                score: 0.5,
                provenance: String::new(),
                alias: "#1".into(),
            }],
            coverage: Coverage::Partial,
            gaps: String::new(),
            tool_ok_count: 1,
        }
    }

    #[test]
    fn evidence_from_tool_results_extracts_lexical_hit() {
        let tr = ToolResult {
            tool: "lexical_retrieval".into(),
            version: "1.0".into(),
            status: ToolStatus::Ok,
            data: Some(json!({
                "chunks": [{
                    "chunk_id": "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee",
                    "doc_id": "11111111-2222-3333-4444-555555555555",
                    "text": "Antifragility is beyond resilience or robustness.",
                    "score": 0.9
                }]
            })),
            trace: None,
        };
        let evidence = evidence_from_tool_results(std::slice::from_ref(&tr), 0);
        assert_eq!(evidence.len(), 1, "evidence: {evidence:?}");
        assert_eq!(evidence[0].source, "11111111-2222-3333-4444-555555555555");
        assert!(!evidence[0].alias.is_empty(), "alias must be assigned");
    }

    fn doc_read_tr() -> ToolResult {
        ToolResult {
            tool: "doc_read".into(),
            version: "1.0".into(),
            status: ToolStatus::Ok,
            data: Some(json!({
                "doc_id": "doc-1",
                "offset": 0,
                "char_len": 42,
                "total_chars": 100,
                "text": "窗口内完整正文",
                "source_locator": "第 1–2 块",
                "chunks": [
                    {"chunk_id": "c1", "offset": 0, "len": 20},
                    {"chunk_id": "c2", "offset": 20, "len": 22}
                ]
            })),
            trace: None,
        }
    }

    #[test]
    fn evidence_from_tool_results_emits_doc_read_window() {
        // The failed-turn regression: a budget-stopped worker that only ran
        // doc_read produced n_hits=0 — covered chunks carry no per-chunk text,
        // so the window body must become the evidence item.
        let evidence = evidence_from_tool_results(&[doc_read_tr()], 0);
        assert_eq!(evidence.len(), 1, "evidence: {evidence:?}");
        assert_eq!(evidence[0].content, "窗口内完整正文");
        assert_eq!(evidence[0].source, "doc-1");
        assert_eq!(evidence[0].alias, "#1", "first covered chunk's alias");
        assert_eq!(evidence[0].provenance, "c1");
    }

    #[test]
    fn doc_read_covered_chunks_consume_alias_numbers() {
        let lexical = ToolResult {
            tool: "lexical_retrieval".into(),
            version: "1.0".into(),
            status: ToolStatus::Ok,
            data: Some(json!({
                "chunks": [{"chunk_id": "c9", "doc_id": "doc-1", "text": "hit", "score": 0.9}]
            })),
            trace: None,
        };
        let evidence = evidence_from_tool_results(&[doc_read_tr(), lexical.clone()], 0);
        assert_eq!(evidence.len(), 2);
        assert_eq!(evidence[0].alias, "#1", "window anchors first covered chunk");
        assert_eq!(evidence[1].alias, "#3", "two covered chunks consumed #1,#2");
        // Resolution stream agrees: c1, c2, then c9.
        let stream = crate::helpers::selected::alias_chunk_ids_in_order(&[
            doc_read_tr(),
            lexical,
        ]);
        assert_eq!(stream, vec!["c1", "c2", "c9"]);
    }

    #[test]
    fn worker_pack_gaps_marks_budget_exhaustion() {
        assert_eq!(worker_pack_gaps(3, false, true), "budget_exhausted:traversal_incomplete");
        assert_eq!(
            worker_pack_gaps(0, false, true),
            "rag_sac_empty;budget_exhausted:traversal_incomplete"
        );
        assert_eq!(worker_pack_gaps(0, true, false), "rag_sac_error");
        assert_eq!(worker_pack_gaps(3, false, false), "");
    }

    #[test]
    fn evidence_from_tool_results_skips_non_ok_or_empty_text() {
        let err_tr = ToolResult {
            tool: "lexical_retrieval".into(),
            version: "1.0".into(),
            status: ToolStatus::Error,
            data: Some(json!({ "chunks": [{ "chunk_id": "x", "text": "hi", "score": 0.5 }] })),
            trace: None,
        };
        assert!(evidence_from_tool_results(std::slice::from_ref(&err_tr), 0).is_empty());

        let empty_text = ToolResult {
            tool: "lexical_retrieval".into(),
            version: "1.0".into(),
            status: ToolStatus::Ok,
            data: Some(json!({ "chunks": [{ "chunk_id": "x", "text": "", "score": 0.5 }] })),
            trace: None,
        };
        assert!(evidence_from_tool_results(std::slice::from_ref(&empty_text), 0).is_empty());
    }

    #[test]
    fn dual_briefs_two_channels() {
        let b = host_default_briefs(
            "对比报告与行业实践",
            ActivatedCaps {
                rag: true,
                search: true,
            },
        );
        assert_eq!(b.len(), 2);
        assert!(b
            .iter()
            .any(|x| x.sub_task.preferred_source == PreferredSource::Rag));
        assert!(b
            .iter()
            .any(|x| x.sub_task.preferred_source == PreferredSource::Web));
    }

    #[test]
    fn rag_only_one_brief() {
        let b = host_default_briefs(
            "q",
            ActivatedCaps {
                rag: true,
                search: false,
            },
        );
        assert_eq!(b.len(), 1);
        assert_eq!(b[0].sub_task.preferred_source, PreferredSource::Rag);
    }

    #[test]
    fn search_only_one_web_brief() {
        let b = host_default_briefs(
            "什么是 BYOK",
            ActivatedCaps {
                rag: false,
                search: true,
            },
        );
        assert_eq!(b.len(), 1);
        assert_eq!(b[0].sub_task.preferred_source, PreferredSource::Web);
    }

    #[test]
    fn rebrief_when_empty_insufficient() {
        let packs = vec![empty_pack_id("rag", "t_rag"), empty_pack_id("web", "t_web")];
        let ids = packs_needing_rebrief(&packs);
        assert_eq!(ids, vec!["t_rag".to_string(), "t_web".to_string()]);
    }

    #[test]
    fn no_rebrief_when_partial_hits() {
        let packs = vec![partial_pack("rag"), partial_pack("web")];
        assert!(packs_needing_rebrief(&packs).is_empty());
    }

    #[test]
    fn rebrief_only_empty_facet() {
        // 同一通道两个 facet 的 pack：只补空的那一路。
        let packs = vec![partial_pack_id("rag", "t1/f1"), empty_pack_id("rag", "t1/f2")];
        assert_eq!(packs_needing_rebrief(&packs), vec!["t1/f2".to_string()]);
    }

    #[test]
    fn no_rebrief_for_missing_pack_lead_omitted_channel() {
        // Lead dispatched web only; host must not invent rag re-brief.
        let packs = vec![partial_pack("web")];
        assert!(packs_needing_rebrief(&packs).is_empty());
    }

    #[test]
    fn merge_pack_prefers_more_evidence() {
        let mut packs = vec![empty_pack("rag")];
        merge_or_push_pack(&mut packs, partial_pack("rag"));
        assert_eq!(packs.len(), 1);
        assert_eq!(packs[0].evidence.len(), 1);
        assert_eq!(packs[0].coverage, Coverage::Partial);
    }

    #[test]
    fn merge_keeps_distinct_facets_of_same_channel() {
        let mut packs = vec![partial_pack_id("rag", "t1/f1")];
        merge_or_push_pack(&mut packs, partial_pack_id("rag", "t1/f2"));
        assert_eq!(packs.len(), 2, "facet packs must coexist");
    }

    #[test]
    fn rebrief_rebuilds_only_empty_facet_with_same_slot() {
        // 原始 brief：t1 带两个 facet；f2 空 → 补派 brief 只含 f2，且 scoped id 不变。
        let mut brief = host_default_briefs(
            "q",
            ActivatedCaps {
                rag: true,
                search: false,
            },
        )
        .remove(0);
        brief.sub_task.id = "t1".into();
        brief.sub_task.facets = vec![
            crate::lead_workers::Facet {
                id: "f1".into(),
                objective: "侧 A".into(),
            },
            crate::lead_workers::Facet {
                id: "f2".into(),
                objective: "侧 B".into(),
            },
        ];
        let prior = vec![
            partial_pack_id("rag", "t1/f1"),
            empty_pack_id("rag", "t1/f2"),
        ];
        let targets = packs_needing_rebrief(&prior);
        let briefs = host_rebrief_briefs(&prior, &targets, &[brief]);
        assert_eq!(briefs.len(), 1);
        assert_eq!(briefs[0].sub_task.facets.len(), 1);
        assert_eq!(briefs[0].sub_task.facets[0].id, "f2");
        // 重新 scope 后仍是 t1/f2 → merge 时替换空槽位。
        let eff = briefs[0].sub_task.effective_facets();
        assert_eq!(eff[0].id, "t1/f2");
    }

    #[test]
    fn rebrief_single_unit_clones_original_brief() {
        let brief = host_default_briefs(
            "q",
            ActivatedCaps {
                rag: false,
                search: true,
            },
        )
        .remove(0);
        let prior = vec![empty_pack_id("web", "t_web")];
        let targets = packs_needing_rebrief(&prior);
        let briefs = host_rebrief_briefs(&prior, &targets, std::slice::from_ref(&brief));
        assert_eq!(briefs.len(), 1);
        assert_eq!(briefs[0].sub_task.id, "t_web");
        assert!(
            validate_task_brief(
                &briefs[0],
                ActivatedCaps {
                    rag: false,
                    search: true
                }
            )
            .is_ok()
        );
    }

    #[test]
    fn rebrief_reruns_the_model_sandbox_on_route() {
        use contracts::ToolStatus;
        fn ok(tool: &str) -> ToolResult {
            ToolResult {
                tool: tool.into(),
                version: "1.0".into(),
                status: ToolStatus::Ok,
                data: None,
                trace: None,
            }
        }
        // 2026-09-26: host lexical fallback retired — every re-brief state
        // (nothing used / lexical dead / all used / error-only) re-runs the
        // model sandbox, which reaches route/grep itself.
        assert_eq!(rebrief_tool_choice(prior_tool_stats(&[])), "route");
        assert_eq!(
            rebrief_tool_choice(prior_tool_stats(&[ok("route")])),
            "route"
        );
        let mut err = ok("doc_grep");
        err.status = ToolStatus::Error;
        assert_eq!(rebrief_tool_choice(prior_tool_stats(&[err])), "route");
    }

    #[test]
    fn max_rebrief_waves_is_one() {        assert_eq!(MAX_REBRIEF_WAVES, 1);
    }

    #[test]
    fn evidence_alias_numbering_matches_delivery_replay() {
        let tr = ToolResult {
            tool: "lexical_retrieval".into(),
            version: "1.0".into(),
            status: ToolStatus::Ok,
            data: Some(json!({"chunks": [
                {"chunk_id": "c1", "text": "alpha"},
                {"text": "orphan"},
                {"chunk_id": "c2", "text": ""},
                {"chunk_id": "c3", "text": "gamma"},
            ]})),
            trace: None,
        };
        let evidence = evidence_from_tool_results(std::slice::from_ref(&tr), 0);
        // orphan has text but no chunk_id → uncitable (no alias, no number consumed);
        // c2 consumes #2 but empty text yields no evidence item.
        let aliases: Vec<&str> = evidence.iter().map(|e| e.alias.as_str()).collect();
        assert_eq!(aliases, vec!["#1", "", "#3"]);
        assert_eq!(
            crate::helpers::selected::alias_chunk_ids_in_order(std::slice::from_ref(&tr)),
            vec!["c1", "c2", "c3"]
        );
        // Wave continuity: a re-brief wave starts after the 3 consumed numbers.
        let tr2 = ToolResult {
            tool: "lexical_retrieval".into(),
            version: "1.0".into(),
            status: ToolStatus::Ok,
            data: Some(json!({"chunks": [{"chunk_id": "c4", "text": "delta"}]})),
            trace: None,
        };
        let evidence2 = evidence_from_tool_results(std::slice::from_ref(&tr2), 3);
        assert_eq!(evidence2[0].alias, "#4");
    }

    #[test]
    fn web_leaf_payload_deserializes_and_builds_citations() {
        let resp = |q: &str, title: &str, url: &str, snippet: &str| {
            (
                q.to_string(),
                avrag_search::SearchResponse {
                    query_type: "web".into(),
                    sub_queries: vec![q.into()],
                    results: vec![avrag_search::SearchResult {
                        title: title.into(),
                        url: url.into(),
                        snippet: snippet.into(),
                        citation_index: None,
                    }],
                    synthesized_answer: String::new(),
                    llm_usage: None,
                },
            )
        };
        let merged = merge_search_responses(
            &[
                resp("q1", "T1", "https://a.example/1", "snippet one"),
                resp("q2", "T2", "https://b.example/2", "snippet two"),
            ],
            80,
        );
        let tr = web_search_tool_result(&merged);
        assert!(
            serde_json::from_value::<avrag_search::SearchResponse>(tr.data.clone().unwrap()).is_ok()
        );
        let citations = crate::helpers::build_search_citations_from_tool_results(
            std::slice::from_ref(&tr),
        );
        assert_eq!(citations.len(), 2);
        assert_eq!(citations[0].citation_id, 1);
        assert_eq!(citations[1].citation_id, 2);
    }

    // ── D5 doc_digest e2e: single mounted doc + coverage ask reads the whole
    //    body through doc_read windows — no Lead plan, no route/facet, no
    //    worker SaC, and no LLM call inside the retrieve leg. ──

    /// Records every port method the retrieve leg touches; `body_window`
    /// serves a two-window canned body, every other method lands on the
    /// forbidden list so a stray route/bm25/facet call fails the test.
    struct DigestPlane {
        doc_id: uuid::Uuid,
        body_len: i64,
        body_window_calls: std::sync::Mutex<Vec<(i64, i64)>>,
        forbidden: std::sync::Mutex<Vec<String>>,
    }

    impl DigestPlane {
        fn new(doc_id: uuid::Uuid, body_len: i64) -> Self {
            Self {
                doc_id,
                body_len,
                body_window_calls: std::sync::Mutex::new(Vec::new()),
                forbidden: std::sync::Mutex::new(Vec::new()),
            }
        }
        fn forbid(&self, name: &str) {
            self.forbidden
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .push(name.to_string());
        }
    }

    #[async_trait::async_trait]
    impl avrag_retrieval_data_plane::RetrievalReadPort for DigestPlane {
        async fn search_bm25(
            &self,
            _request: avrag_retrieval_data_plane::Bm25SearchRequest,
        ) -> anyhow::Result<avrag_retrieval_data_plane::Bm25SearchOutput> {
            self.forbid("search_bm25");
            Ok(avrag_retrieval_data_plane::Bm25SearchOutput {
                chunks: Vec::new(),
                trace: avrag_retrieval_data_plane::Bm25SearchTrace {
                    backend: "stub".into(),
                    raw_hit_count: 0,
                    hydrated_hit_count: 0,
                    fallback_reason: None,
                },
            })
        }

        async fn body_window(
            &self,
            _auth: &contracts::auth_runtime::AuthContext,
            doc_id: uuid::Uuid,
            offset: i64,
            len: i64,
        ) -> anyhow::Result<avrag_retrieval_data_plane::BodyWindow> {
            assert_eq!(doc_id, self.doc_id, "body_window hit an out-of-scope doc");
            self.body_window_calls
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .push((offset, len));
            let end = (offset + len).min(self.body_len);
            let n = (end - offset).max(0);
            Ok(avrag_retrieval_data_plane::BodyWindow {
                total_chars: self.body_len,
                chunks: if n == 0 {
                    Vec::new()
                } else {
                    vec![avrag_retrieval_data_plane::BodyWindowChunk {
                        chunk_id: uuid::Uuid::new_v4(),
                        body_offset: offset,
                        body_len: n,
                        text: "正文段落。".repeat(n as usize / 5),
                        source_locator: None,
                    }]
                },
            })
        }

        async fn count_text_chunks(
            &self,
            _auth: &contracts::auth_runtime::AuthContext,
            _doc_ids: &[uuid::Uuid],
        ) -> anyhow::Result<usize> {
            self.forbid("count_text_chunks");
            Ok(0)
        }

        async fn facet_postings(
            &self,
            _auth: &contracts::auth_runtime::AuthContext,
            _axis: &str,
            _label: &str,
            _theta: f64,
            _doc_ids: &[uuid::Uuid],
            _limit: usize,
        ) -> anyhow::Result<Vec<avrag_retrieval_data_plane::FacetPosting>> {
            self.forbid("facet_postings");
            Ok(Vec::new())
        }

        async fn facet_chunk_rows(
            &self,
            _auth: &contracts::auth_runtime::AuthContext,
            _labels: &[(String, String)],
            _theta: f64,
            _doc_ids: &[uuid::Uuid],
        ) -> anyhow::Result<Vec<avrag_retrieval_data_plane::FacetChunkRow>> {
            self.forbid("facet_chunk_rows");
            Ok(Vec::new())
        }
    }

    /// Verdict stub: the judge is a trait — the e2e drives the matrix cells
    /// directly instead of stubbing HTTP.
    struct StubJev {
        probs: std::collections::BTreeMap<String, f64>,
    }

    #[async_trait::async_trait]
    impl avrag_rag_core_ports::jev::JevPort for StubJev {
        async fn evaluate(
            &self,
            _auth: &contracts::auth_runtime::AuthContext,
            _feature: &str,
            _stage: &str,
            _state: serde_json::Value,
            _questions: &std::collections::BTreeMap<
                String,
                avrag_rag_core_ports::jev::NoulQuestion,
            >,
        ) -> Result<
            avrag_rag_core_ports::jev::JevResponse,
            avrag_rag_core_ports::jev::JevError,
        > {
            Ok(avrag_rag_core_ports::jev::JevResponse {
                model: "stub".into(),
                answers: self.probs.clone(),
                input_tokens: 0,
                output_tokens: 0,
            })
        }
    }

    fn stub_llm() -> avrag_llm::LlmClient {
        avrag_llm::LlmClient::new(avrag_llm::ModelProviderConfig {
            base_url: "http://127.0.0.1:1".to_string(), // unreachable on purpose
            api_key: String::new(),
            model: "test".to_string(),
            timeout_ms: 500,
            api_style: None,
            dimensions: None,
            enable_thinking: None,
            enable_cache: None,
            rpm_limit: None,
            tpm_limit: None,
        })
    }

    fn probs(pairs: &[(&str, f64)]) -> std::collections::BTreeMap<String, f64> {
        pairs.iter().map(|(k, v)| (k.to_string(), *v)).collect()
    }

    #[tokio::test]
    async fn doc_digest_walk_reads_body_sequentially_without_route() {
        use crate::events::{AgentEvent, CollectingSink};
        use std::sync::Arc;

        let doc_id = uuid::Uuid::new_v4();
        // Two-window body: > one 64K read, < the 8-window cap.
        let body_len = 100_000i64;
        let plane = Arc::new(DigestPlane::new(doc_id, body_len));
        let jev: Arc<dyn avrag_rag_core_ports::jev::JevPort> = Arc::new(StubJev {
            probs: probs(&[("grain_whole", 0.9), ("scope_single", 0.9)]),
        });

        let mut loop_ = ReActLoop::new(
            Arc::new(stub_llm()),
            Arc::new(agent_tools::capability::CapabilityRegistry::standard()),
        );
        let config = avrag_rag_core::test_doubles::test_rag_config()
            .with_jev(Some(jev));
        loop_.deps.rag_runtime = Some(Arc::new(avrag_rag_core::RagRuntime::with_data_plane(
            config,
            plane.clone(),
        )));

        let mut mode = crate::react_loop::config::load_mode_config("rag").unwrap();
        // Production fills sdk_primitives from request capabilities upstream.
        mode.sdk_primitives = crate::react_loop::sdk_primitives_for_caps(true, false)
            .iter()
            .map(|s| s.to_string())
            .collect();
        let request = crate::runtime::AgentRequest {
            kind: crate::AgentKind::Rag,
            query: "这篇文章讲的是什么".to_string(),
            doc_scope: vec![doc_id.to_string()],
            ..digest_request_defaults()
        };
        let auth = crate::runtime::stub_agent_auth();
        let mut state = digest_state();
        let sink = CollectingSink::new();
        let cancel = CancellationToken::new();

        loop_
            .run_lead_workers_retrieve(
                &mode,
                &request,
                &auth,
                &mode.loop_exit_for_mode(),
                &crate::react_loop::StandardLoopHooks::default(),
                &cancel,
                &mut state,
                &sink,
            )
            .await
            .expect("digest retrieve leg");

        // Windows only — two sequential doc_read calls covered the body.
        let calls = plane
            .body_window_calls
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        assert_eq!(calls.len(), 2, "sequential windows: {calls:?}");
        assert_eq!(calls[0], (0, DIGEST_READ_LEN as i64));
        assert_eq!(calls[1].0, DIGEST_READ_LEN as i64);
        assert!(
            plane
                .forbidden
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .is_empty(),
            "route/lexical/facet must not run on the digest path"
        );
        assert!(
            state
                .tool_results
                .iter()
                .all(|r| r.tool == "doc_read" && r.status == ToolStatus::Ok),
            "every captured tool result is an ok doc_read"
        );
        assert!(state.tool_results.len() == 2);

        let eval = sink
            .into_events()
            .into_iter()
            .find_map(|e| match e {
                AgentEvent::Evaluation { signals, .. } => signals,
                _ => None,
            })
            .expect("evaluation event");
        assert_eq!(eval["doc_digest_path"], true);
        assert_eq!(eval["n_packs"], 1);
        assert_eq!(eval["channels"][0]["coverage"], "sufficient");
        assert!(
            eval["channels"][0]["n_evidence"].as_u64().unwrap_or(0) >= 1,
            "digest windows must surface as evidence: {eval}"
        );
    }

    /// A scoped point-fact ask must NOT take the digest path — it stays on
    /// Lead + workers even with a single mounted doc (LLM unreachable → host
    /// fallback briefs, workers error out; the assertions only need the
    /// path decision and the untouched read plane).
    #[tokio::test]
    async fn point_fact_ask_stays_off_digest_path() {
        use crate::events::{AgentEvent, CollectingSink};
        use std::sync::Arc;

        let doc_id = uuid::Uuid::new_v4();
        let plane = Arc::new(DigestPlane::new(doc_id, 100_000));
        let jev: Arc<dyn avrag_rag_core_ports::jev::JevPort> = Arc::new(StubJev {
            probs: probs(&[("grain_partial", 0.9), ("scope_single", 0.9)]),
        });
        let mut loop_ = ReActLoop::new(
            Arc::new(stub_llm()),
            Arc::new(agent_tools::capability::CapabilityRegistry::standard()),
        );
        let config = avrag_rag_core::test_doubles::test_rag_config()
            .with_jev(Some(jev));
        loop_.deps.rag_runtime = Some(Arc::new(avrag_rag_core::RagRuntime::with_data_plane(
            config,
            plane.clone(),
        )));

        let mut mode = crate::react_loop::config::load_mode_config("rag").unwrap();
        mode.sdk_primitives = crate::react_loop::sdk_primitives_for_caps(true, false)
            .iter()
            .map(|s| s.to_string())
            .collect();
        let request = crate::runtime::AgentRequest {
            kind: crate::AgentKind::Rag,
            query: "这篇文档第三章的拉伸强度是多少".to_string(),
            doc_scope: vec![doc_id.to_string()],
            ..digest_request_defaults()
        };
        let auth = crate::runtime::stub_agent_auth();
        let mut state = digest_state();
        let sink = CollectingSink::new();

        let _ = loop_
            .run_lead_workers_retrieve(
                &mode,
                &request,
                &auth,
                &mode.loop_exit_for_mode(),
                &crate::react_loop::StandardLoopHooks::default(),
                &CancellationToken::new(),
                &mut state,
                &sink,
            )
            .await;

        let eval = sink
            .into_events()
            .into_iter()
            .find_map(|e| match e {
                AgentEvent::Evaluation { signals, .. } => signals,
                _ => None,
            })
            .expect("evaluation event");
        assert_eq!(eval["doc_digest_path"], false);
        assert!(
            plane
                .body_window_calls
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .is_empty(),
            "point-fact ask must not sequential-read the doc"
        );
    }

    // ── D4 resume e2e: a stored cursor + judged resume ask continues the
    //    deterministic walk at next_offset — even with no fresh mounts. ──

    #[tokio::test]
    async fn resume_turn_continues_digest_from_stored_offset() {
        use crate::events::{AgentEvent, CollectingSink};
        use std::sync::Arc;

        let doc_id = uuid::Uuid::new_v4();
        let body_len = 100_000i64;
        let plane = Arc::new(DigestPlane::new(doc_id, body_len));
        let jev: Arc<dyn avrag_rag_core_ports::jev::JevPort> = Arc::new(StubJev {
            probs: probs(&[("action_resume", 0.9)]),
        });
        let mut loop_ = ReActLoop::new(
            Arc::new(stub_llm()),
            Arc::new(agent_tools::capability::CapabilityRegistry::standard()),
        );
        let config = avrag_rag_core::test_doubles::test_rag_config()
            .with_jev(Some(jev));
        loop_.deps.rag_runtime = Some(Arc::new(avrag_rag_core::RagRuntime::with_data_plane(
            config,
            plane.clone(),
        )));

        let mut mode = crate::react_loop::config::load_mode_config("rag").unwrap();
        mode.sdk_primitives = crate::react_loop::sdk_primitives_for_caps(true, false)
            .iter()
            .map(|s| s.to_string())
            .collect();
        let mut request = crate::runtime::AgentRequest {
            kind: crate::AgentKind::Rag,
            query: "继续".to_string(),
            // No fresh mounts — the cursor restores scope from last turn.
            doc_scope: vec![],
            ..digest_request_defaults()
        };
        request.metadata.insert(
            "resume_state".to_string(),
            serde_json::json!({
                "v": 1,
                "docs": [{"doc_id": doc_id.to_string(), "title": "T", "next_offset": DIGEST_READ_LEN}],
                "gaps": "doc_digest:truncated_at_char_cap",
                "query": "这篇文章讲的是什么",
            }),
        );
        let auth = crate::runtime::stub_agent_auth();
        let mut state = digest_state();
        let sink = CollectingSink::new();
        let cancel = CancellationToken::new();

        loop_
            .run_lead_workers_retrieve(
                &mode,
                &request,
                &auth,
                &mode.loop_exit_for_mode(),
                &crate::react_loop::StandardLoopHooks::default(),
                &cancel,
                &mut state,
                &sink,
            )
            .await
            .expect("resume retrieve leg");

        let calls = plane
            .body_window_calls
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        // Single tail window: started at the stored offset, not the head.
        assert_eq!(calls.len(), 1, "resume reads only the tail: {calls:?}");
        assert_eq!(calls[0].0, DIGEST_READ_LEN as i64);
        let eval = sink
            .into_events()
            .into_iter()
            .find_map(|e| match e {
                AgentEvent::Evaluation { signals, .. } => signals,
                _ => None,
            })
            .expect("evaluation event");
        assert_eq!(eval["doc_digest_path"], true);
        // Tail completes the body → no new cursor is persisted.
        assert!(eval["resume_state"].is_null(), "{eval}");
    }

    #[tokio::test]
    async fn resume_turn_persists_new_cursor_when_still_truncated() {
        use crate::events::{AgentEvent, CollectingSink};
        use std::sync::Arc;

        let doc_id = uuid::Uuid::new_v4();
        // Body beyond 8 windows from the resume point → still truncated.
        let body_len = (DIGEST_READ_LEN as i64) * 10;
        let plane = Arc::new(DigestPlane::new(doc_id, body_len));
        let jev: Arc<dyn avrag_rag_core_ports::jev::JevPort> = Arc::new(StubJev {
            probs: probs(&[("action_resume", 0.9)]),
        });
        let mut loop_ = ReActLoop::new(
            Arc::new(stub_llm()),
            Arc::new(agent_tools::capability::CapabilityRegistry::standard()),
        );
        let config = avrag_rag_core::test_doubles::test_rag_config()
            .with_jev(Some(jev));
        loop_.deps.rag_runtime = Some(Arc::new(avrag_rag_core::RagRuntime::with_data_plane(
            config,
            plane.clone(),
        )));

        let mut mode = crate::react_loop::config::load_mode_config("rag").unwrap();
        mode.sdk_primitives = crate::react_loop::sdk_primitives_for_caps(true, false)
            .iter()
            .map(|s| s.to_string())
            .collect();
        let mut request = crate::runtime::AgentRequest {
            kind: crate::AgentKind::Rag,
            query: "继续".to_string(),
            doc_scope: vec![],
            ..digest_request_defaults()
        };
        request.metadata.insert(
            "resume_state".to_string(),
            serde_json::json!({
                "v": 1,
                "docs": [{"doc_id": doc_id.to_string(), "title": "T", "next_offset": 0}],
                "gaps": "doc_digest:truncated_at_char_cap",
                "query": "讲什么",
            }),
        );
        let auth = crate::runtime::stub_agent_auth();
        let mut state = digest_state();
        let sink = CollectingSink::new();
        let cancel = CancellationToken::new();

        loop_
            .run_lead_workers_retrieve(
                &mode,
                &request,
                &auth,
                &mode.loop_exit_for_mode(),
                &crate::react_loop::StandardLoopHooks::default(),
                &cancel,
                &mut state,
                &sink,
            )
            .await
            .expect("resume retrieve leg");

        let eval = sink
            .into_events()
            .into_iter()
            .find_map(|e| match e {
                AgentEvent::Evaluation { signals, .. } => signals,
                _ => None,
            })
            .expect("evaluation event");
        // Still truncated → a fresh cursor advanced past this turn's reads.
        let cursor = &eval["resume_state"]["docs"][0];
        assert_eq!(cursor["doc_id"], doc_id.to_string());
        assert_eq!(
            cursor["next_offset"].as_u64().unwrap(),
            DIGEST_READ_LEN * DIGEST_MAX_WINDOWS as u64
        );
    }

    fn digest_request_defaults() -> crate::runtime::AgentRequest {
        crate::runtime::AgentRequest {
            kind: crate::AgentKind::Rag,
            query: String::new(),
            workspace_id: None,
            session_id: None,
            doc_scope: vec![],
            messages: vec![],
            user_preferences: None,
            debug: false,
            stream: false,
            language: None,
            auth: crate::runtime::stub_agent_auth(),
            docscope_metadata: None,
            metadata: Default::default(),
            cancellation_token: None,
            guard_pipeline: None,
            preferred_tools: vec![],
            format_hint: None,
            max_iterations: None,
        }
    }

    fn digest_state() -> IterationState {
        IterationState {
            messages: vec![ChatMessage::user("test")],
            disclosed: super::super::assembler::DisclosedState::default(),
            tool_results: vec![],
            total_tool_calls: 0,
            consecutive_sandbox_errors: 0,
            reasoning_acc: String::new(),
            answer_deltas_streamed: false,
            compile_continuations: 0,
            retrieval_aliases: std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0)),
            evidence: super::super::evidence_pool::EvidencePool::new(),
            knockout: crate::helpers::shared_knockout(),
            ews: crate::helpers::EwsState::new(),
            session_fs: std::sync::Arc::new(super::super::session_fs::SessionFs::new()),
            sdk_allowed: std::sync::Arc::new(std::collections::HashSet::new()),
            query_card: None,
            max_iterations: 100,
        }
    }
}
