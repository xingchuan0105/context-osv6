//! Input guards — run before the RAG pipeline.
//!
//! Attack-intent detection (prompt injection, privilege escalation wording)
//! is no longer lexical: the Jev `safety` axis judges it at chat preflight
//! (`prompts/jev/safety-labels.md`, stage `safety_preflight`), and
//! payload-bearing chunks are suppressed at evidence intake via the
//! `chunk_facet` safety verdicts. What remains here is the structural scope
//! contract — a check only the host can make, not a content heuristic.

mod scope;

pub use scope::ScopeGuard;

use contracts::chat::GuardResult;
use uuid::Uuid;

/// Context passed to all input guards.
#[derive(Debug, Clone)]
pub struct InputGuardContext<'a> {
    pub query: &'a str,
    pub owner_user_id: Uuid,
    pub user_id: Uuid,
    pub doc_scope: &'a [String],
    pub workspace_id: Option<Uuid>,
    pub trace_id: Option<String>,
}

/// Individual input guard — returns `None` if passed, `Some(GuardResult)` if blocked.
pub trait InputGuard: Send + Sync {
    fn check(&self, ctx: &InputGuardContext<'_>) -> Option<GuardResult>;
    fn name(&self) -> &'static str;
}

/// Pipeline of input guards — runs sequentially, returns first blocking result.
pub struct InputGuardPipeline {
    guards: Vec<Box<dyn InputGuard>>,
}

impl InputGuardPipeline {
    pub fn new() -> Self {
        let guards: Vec<Box<dyn InputGuard>> = vec![Box::new(ScopeGuard::new())];
        Self { guards }
    }

    /// Run all guards. Returns `None` if all passed, or `Some(result)` for the first blocking guard.
    pub fn run(&self, ctx: &InputGuardContext<'_>) -> Option<GuardResult> {
        for guard in &self.guards {
            if let Some(result) = guard.check(ctx)
                && !result.passed
            {
                return Some(result);
            }
        }
        None
    }
}

impl Default for InputGuardPipeline {
    fn default() -> Self {
        Self::new()
    }
}
