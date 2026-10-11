//! Retrieval-intent verdict (D5, plan
//! `docs/plans/2026-10-11-retrieval-degradation-status-events.md`).
//!
//! Host-side deterministic dispatch over a **Jev `noul` verdict** — the same
//! System One batch judge the facet runtime uses. The judge scores each
//! dimension independently (scope, grain, channel); the host owns the facts
//! (mounted count, active capabilities) and resolves the matrix:
//!
//! - `whole` high → deterministic `doc_read` walk, one pack per mounted doc;
//!   on double-high with `partial` the digest still wins (read more, never
//!   miss coverage — the point question answers fine from a full body).
//! - anything else → the existing Lead + worker wave, unchanged. The verdict
//!   rides along as a plan observation so the Lead inherits the shape hint
//!   (point-fact / exhaustive / web-needed) without trusting self-reports.
//!
//! Missing judge, judge error, or no confident dimension all degrade to
//! `General` — the status quo path, never a regression.

use std::collections::BTreeMap;
use std::sync::Arc;

use avrag_rag_core_ports::jev::{JevPort, NoulQuestion};
use contracts::auth_runtime::AuthContext;
use serde_json::json;

use super::plan_context::DocScopeSummary;

/// What the host decided this retrieval leg is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RetrievalIntent {
    /// Whole-document understanding on a single mounted doc. Payload = doc_id
    /// for the deterministic `doc_read` window walk (skips route/facet).
    DocDigest(String),
    /// Whole-document asks spanning several mounted docs — run the same
    /// deterministic walk per doc (each yields its own pack).
    PerDocDigest(Vec<String>),
    /// The judge says "continue prior work" and a resume_state exists —
    /// payload is the raw state JSON; the caller interprets the cursor
    /// (digest offset vs. generic remaining-scope hint).
    Resume(serde_json::Value),
    /// Everything else → existing Lead plan + worker SaC path.
    General,
}

/// The judge's raw scores after host resolution — telemetry + plan hint.
#[derive(Debug, Clone)]
pub struct IntentVerdict {
    pub intent: RetrievalIntent,
    /// External/current-info need per the judge (drives merge hints and the
    /// `needs_web_channel` gap when the web leg is not active).
    pub web_needed: bool,
    /// The verdict could not be obtained (judge absent/errored, nothing to
    /// judge) or a confident verdict was declined by host policy (per-doc
    /// cap). A confident `partial`/`exhaustive`/`conversation` answer that
    /// routes to `General` is a verdict, not a fallback.
    pub fell_back: bool,
    /// Raw per-question probabilities, for the evaluation signal.
    pub probs: BTreeMap<String, f64>,
}

impl Default for IntentVerdict {
    fn default() -> Self {
        Self {
            intent: RetrievalIntent::General,
            web_needed: false,
            fell_back: false,
            probs: BTreeMap::new(),
        }
    }
}

/// `grain_whole` confidence threshold. Read-more resolution lives in the
/// dispatch rule below, so one threshold is enough — `partial` never vetoes,
/// it only fails to dominate on its own.
const INTENT_THETA: f64 = 0.5;
/// `PerDocDigest` walk cap: beyond this a "each doc" ask is really a survey
/// ask — `route` fan-out is the right tool, so fall back to the Lead path.
const PER_DOC_DIGEST_MAX: usize = 4;

/// Question set parsed from `prompts/jev/intent-verdict.md` — wording lives
/// in the asset; code only knows ids.
const INTENT_VERDICT_MD: &str = include_str!("../../../../prompts/jev/intent-verdict.md");

struct IntentQuestion {
    id: &'static str,
    instructions: String,
    when_true: String,
    when_false: String,
}

fn intent_questions() -> &'static [IntentQuestion] {
    static QUESTIONS: std::sync::OnceLock<Vec<IntentQuestion>> = std::sync::OnceLock::new();
    QUESTIONS.get_or_init(|| parse_intent_questions(INTENT_VERDICT_MD).expect("intent-verdict.md malformed"))
}

/// Parse the `## Questions` table: `| id | instructions | true | false |`.
fn parse_intent_questions(md: &str) -> Result<Vec<IntentQuestion>, String> {
    let mut in_table = false;
    let mut out = Vec::new();
    for line in md.lines() {
        let line = line.trim();
        if line.starts_with("## Questions") {
            in_table = true;
            continue;
        }
        if in_table && line.starts_with("## ") {
            break;
        }
        if !in_table || !line.starts_with('|') {
            continue;
        }
        let cells: Vec<&str> = line
            .split('|')
            .map(str::trim)
            .filter(|c| !c.is_empty())
            .collect();
        if cells.len() != 4 || cells[0] == "id" || cells[0].chars().all(|c| c == '-') {
            continue;
        }
        out.push(IntentQuestion {
            // Box the id once; the table is the closed set the verdict reads.
            id: Box::leak(cells[0].to_string().into_boxed_str()),
            instructions: cells[1].to_string(),
            when_true: cells[2].to_string(),
            when_false: cells[3].to_string(),
        });
    }
    if out.is_empty() {
        return Err("intent-verdict.md: Questions table empty".into());
    }
    Ok(out)
}

fn jev_question_map() -> BTreeMap<String, NoulQuestion> {
    intent_questions()
        .iter()
        .map(|q| {
            (
                q.id.to_string(),
                NoulQuestion::new(
                    q.instructions.clone(),
                    q.when_true.clone(),
                    q.when_false.clone(),
                ),
            )
        })
        .collect()
}

/// One Jev batch → host-resolved intent. `General` carries no payload and
/// means "the ordinary Lead + worker path" — including every ambiguous or
/// failed judgement.
///
/// `web_active` is the WEB-button capability: a confident whole-document ask
/// that also needs external info stays on the full orchestration path when
/// the web leg exists (digest would skip it); when the leg does not exist
/// the digest still runs and the pack carries `needs_web_channel:inactive`.
///
/// `resume_state` is last turn's resumable cursor when one exists (host
/// fact from turn_metadata). A judged resume ask with no stored state is
/// just a query — it falls through to ordinary dispatch.
pub async fn classify(
    jev: Option<&Arc<dyn JevPort>>,
    auth: &AuthContext,
    query: &str,
    rag_active: bool,
    web_active: bool,
    doc_scope: &[DocScopeSummary],
    resume_state: Option<&serde_json::Value>,
) -> IntentVerdict {
    let mut verdict = IntentVerdict::default();
    let mounted = doc_scope.len();
    // A resume turn may carry no fresh mounts — the cursor restores scope.
    let scopeless_resume = mounted == 0 && resume_state.is_some();
    if !rag_active || query.trim().is_empty() || (mounted == 0 && !scopeless_resume) {
        verdict.fell_back = true;
        return verdict;
    }
    let Some(jev) = jev else {
        verdict.fell_back = true;
        return verdict;
    };

    let state = json!({
        "question": query.trim(),
        "mounted": mounted,
    });
    let questions = jev_question_map();
    let resp = match jev
        .evaluate(auth, "chat", "intent_verdict", state, &questions)
        .await
    {
        Ok(r) => r,
        Err(_) => {
            verdict.fell_back = true;
            return verdict;
        }
    };
    verdict.probs = resp.answers;
    let p = |id: &str| verdict.probs.get(id).copied().unwrap_or(0.0);

    verdict.web_needed = p("channel_web") >= INTENT_THETA;

    // Resume asks preempt both grain dispatch and the conversation veto:
    // "继续" is inherently conversation-shaped, so the conversation signal
    // always rides high on it — the stored cursor (host fact) is what makes
    // the resume reading trustworthy, not the question's phrasing.
    if p("action_resume") >= INTENT_THETA {
        if let Some(state) = resume_state {
            verdict.intent = RetrievalIntent::Resume(state.clone());
            return verdict;
        }
    }

    // Conversation-scoped asks are not document asks at all — a resolved
    // verdict, not a fallback.
    if p("scope_conversation") >= INTENT_THETA {
        return verdict;
    }

    // Read-more resolution (user ruling, 裁决1): `whole` at threshold takes
    // the digest path even when `partial` is also high — a scoped ask still
    // answers correctly from a full body; under-reading is the only real
    // failure. `exhaustive` does not preempt: grep traversal is not built as
    // a deterministic path yet, and a whole-body read still covers it.
    let dual_channel = verdict.web_needed && web_active;
    if p("grain_whole") >= INTENT_THETA && !dual_channel {
        verdict.intent = if mounted == 1 {
            RetrievalIntent::DocDigest(doc_scope[0].doc_id.clone())
        } else if mounted <= PER_DOC_DIGEST_MAX {
            RetrievalIntent::PerDocDigest(
                doc_scope.iter().map(|d| d.doc_id.clone()).collect(),
            )
        } else {
            // "Each of 20 docs" is a survey ask — route fan-out serves it.
            // The whole verdict was confident but declined by host policy.
            verdict.fell_back = true;
            RetrievalIntent::General
        };
    }
    // Everything else resolved to General: partial/exhaustive route there by
    // design, dual-channel keeps both legs. Only a judge that gave no
    // confident signal at all counts as a fallback.
    if matches!(verdict.intent, RetrievalIntent::General)
        && !verdict.fell_back
        && !dual_channel
        && !verdict.web_needed
        && p("grain_whole") < INTENT_THETA
        && p("grain_partial") < INTENT_THETA
        && p("grain_exhaustive") < INTENT_THETA
        && p("scope_single") < INTENT_THETA
        && p("scope_multi") < INTENT_THETA
    {
        verdict.fell_back = true;
    }
    verdict
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn question_table_covers_the_matrix() {
        let ids: Vec<&str> = intent_questions().iter().map(|q| q.id).collect();
        for want in [
            "scope_single",
            "scope_multi",
            "grain_whole",
            "grain_partial",
            "grain_exhaustive",
            "channel_web",
            "scope_conversation",
            "action_resume",
        ] {
            assert!(ids.contains(&want), "missing question {want}");
        }
        assert_eq!(ids.len(), 8);
    }

    struct StubJev {
        probs: BTreeMap<String, f64>,
    }

    #[async_trait::async_trait]
    impl JevPort for StubJev {
        async fn evaluate(
            &self,
            _auth: &AuthContext,
            _feature: &str,
            _stage: &str,
            state: serde_json::Value,
            questions: &BTreeMap<String, NoulQuestion>,
        ) -> Result<avrag_rag_core_ports::jev::JevResponse, avrag_rag_core_ports::jev::JevError>
        {
            assert_eq!(state["question"].as_str().unwrap().is_empty(), false);
            assert!(questions.len() == 8);
            Ok(avrag_rag_core_ports::jev::JevResponse {
                model: "stub".into(),
                answers: self.probs.clone(),
                input_tokens: 0,
                output_tokens: 0,
            })
        }
    }

    fn scope(n: usize) -> Vec<DocScopeSummary> {
        (0..n)
            .map(|i| DocScopeSummary {
                doc_id: format!("doc-{i}"),
                title: format!("T{i}"),
                profile_line: String::new(),
            })
            .collect()
    }

    fn auth() -> AuthContext {
        crate::runtime::stub_agent_auth()
    }

    fn probs(pairs: &[(&str, f64)]) -> BTreeMap<String, f64> {
        pairs.iter().map(|(k, v)| (k.to_string(), *v)).collect()
    }

    #[tokio::test]
    async fn whole_high_single_doc_yields_doc_digest() {
        let jev: Arc<dyn JevPort> = Arc::new(StubJev {
            probs: probs(&[("grain_whole", 0.9)]),
        });
        let v = classify(Some(&jev), &auth(), "这篇文章讲的是什么", true, false, &scope(1), None).await;
        assert!(matches!(v.intent, RetrievalIntent::DocDigest(ref d) if d == "doc-0"));
        assert!(!v.fell_back);
    }

    #[tokio::test]
    async fn whole_high_multi_doc_yields_per_doc_digest() {
        let jev: Arc<dyn JevPort> = Arc::new(StubJev {
            probs: probs(&[("grain_whole", 0.9), ("scope_multi", 0.9)]),
        });
        let v = classify(Some(&jev), &auth(), "这几篇各讲什么", true, false, &scope(3), None).await;
        assert!(matches!(v.intent, RetrievalIntent::PerDocDigest(ref ids) if ids.len() == 3));
    }

    #[tokio::test]
    async fn double_high_still_reads_whole_body() {
        // 裁决1: partial competing signal does NOT veto the digest — a scoped
        // ask answers correctly from a full body; under-reading is worse.
        let jev: Arc<dyn JevPort> = Arc::new(StubJev {
            probs: probs(&[("grain_whole", 0.8), ("grain_partial", 0.8)]),
        });
        let v = classify(Some(&jev), &auth(), "总结第三章的要点", true, false, &scope(1), None).await;
        assert!(matches!(v.intent, RetrievalIntent::DocDigest(_)));
    }

    #[tokio::test]
    async fn partial_only_and_ambiguous_fall_back() {
        for (p, fell_back) in [
            (probs(&[("grain_partial", 0.9)]), false),   // confident partial → General is the route
            (probs(&[("grain_partial", 0.6), ("grain_exhaustive", 0.8)]), false),
            (probs(&[]), true),                          // silent judge → fallback
            (probs(&[("scope_conversation", 0.9), ("grain_whole", 0.9)]), false),
        ] {
            let jev: Arc<dyn JevPort> = Arc::new(StubJev { probs: p });
            let v = classify(Some(&jev), &auth(), "q", true, false, &scope(1), None).await;
            assert_eq!(v.intent, RetrievalIntent::General, "probs: {:?}", v.probs);
            assert_eq!(v.fell_back, fell_back, "probs: {:?}", v.probs);
        }
    }

    #[tokio::test]
    async fn over_cap_multi_doc_falls_back_to_survey_path() {
        let jev: Arc<dyn JevPort> = Arc::new(StubJev {
            probs: probs(&[("grain_whole", 0.9), ("scope_multi", 0.9)]),
        });
        let v = classify(Some(&jev), &auth(), "每篇讲什么", true, false, &scope(9), None).await;
        assert_eq!(v.intent, RetrievalIntent::General);
        assert!(v.fell_back); // confident whole verdict declined by the cap
    }

    #[tokio::test]
    async fn dual_channel_whole_stays_on_full_path() {
        // whole + web-needed + WEB button on: digest would skip the web leg,
        // so the full Lead + worker orchestration keeps both legs.
        let jev: Arc<dyn JevPort> = Arc::new(StubJev {
            probs: probs(&[("grain_whole", 0.9), ("channel_web", 0.9)]),
        });
        let v = classify(Some(&jev), &auth(), "总结这篇并对比最新研究", true, true, &scope(1), None).await;
        assert_eq!(v.intent, RetrievalIntent::General);
        assert!(v.web_needed);
        assert!(!v.fell_back); // routing policy, not a failed judgement

        // Same verdict, WEB button off: digest still runs; the pack carries
        // the inactive-channel gap downstream.
        let v = classify(Some(&jev), &auth(), "总结这篇并对比最新研究", true, false, &scope(1), None).await;
        assert!(matches!(v.intent, RetrievalIntent::DocDigest(_)));
        assert!(v.web_needed);
    }

    #[tokio::test]
    async fn no_jev_or_no_scope_short_circuits() {
        let v = classify(None, &auth(), "q", true, false, &scope(1), None).await;
        assert!(v.fell_back);
        let jev: Arc<dyn JevPort> = Arc::new(StubJev {
            probs: probs(&[("grain_whole", 0.9)]),
        });
        let v = classify(Some(&jev), &auth(), "q", true, false, &scope(0), None).await;
        assert!(v.fell_back);
        let v = classify(Some(&jev), &auth(), "q", false, false, &scope(1), None).await;
        assert!(v.fell_back);
    }

    #[tokio::test]
    async fn resume_ask_with_cursor_routes_to_resume() {
        let state = serde_json::json!({"kind": "doc_digest", "docs": [{"doc_id": "doc-0", "next_offset": 512}]});
        let jev: Arc<dyn JevPort> = Arc::new(StubJev {
            probs: probs(&[("action_resume", 0.9)]),
        });
        // Stored cursor + judged resume ask → Resume, even with no fresh mounts.
        let v = classify(Some(&jev), &auth(), "继续", true, false, &scope(0), Some(&state)).await;
        assert!(matches!(v.intent, RetrievalIntent::Resume(_)));
        assert!(!v.fell_back);

        // Same ask, no stored state → ordinary dispatch, not a resume.
        let v = classify(Some(&jev), &auth(), "继续", true, false, &scope(1), None).await;
        assert_eq!(v.intent, RetrievalIntent::General);
    }

    #[tokio::test]
    async fn web_need_propagates_for_merge_hints() {
        let jev: Arc<dyn JevPort> = Arc::new(StubJev {
            probs: probs(&[("grain_partial", 0.9), ("channel_web", 0.9)]),
        });
        let v = classify(Some(&jev), &auth(), "q", true, false, &scope(1), None).await;
        assert!(v.web_needed);
        assert_eq!(v.intent, RetrievalIntent::General);
    }
}
