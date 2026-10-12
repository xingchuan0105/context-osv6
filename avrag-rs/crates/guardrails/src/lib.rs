//! Guardrails crate — input and output guards for the RAG pipeline.
//!
//! Execution order: Input Guards → Retrieval → Generation → Output Guards
//!
//! # Guards
//!
//! - **Input Guards**: workspace scope enforcement (structural). Lexical
//!   attack detection is retired — the Jev `safety` axis judges attack intent
//!   at chat preflight and payload chunks at evidence intake.
//! - **Output Guards**: Prompt leak detection, PII scrubbing

pub mod input;
pub mod output;

use contracts::chat::{DegradeReason, DegradeTraceItem, GuardReport, GuardResult};
use uuid::Uuid;

/// Main guard pipeline — orchestrates input and output guards.
pub struct GuardPipeline {
    input: input::InputGuardPipeline,
    output: output::OutputGuardPipeline,
}

impl GuardPipeline {
    /// Create a new GuardPipeline with all sub-guards initialized.
    pub fn new() -> Self {
        Self {
            input: input::InputGuardPipeline::new(),
            output: output::OutputGuardPipeline::new(),
        }
    }

    /// C7: pipeline whose prompt-leak guard uses a dynamic fingerprint source
    /// set (e.g. scanned from the runtime prompt dirs at bootstrap).
    pub fn with_prompt_sources(sources: Vec<(String, String)>) -> Self {
        Self {
            input: input::InputGuardPipeline::new(),
            output: output::OutputGuardPipeline::with_prompt_sources(sources),
        }
    }

    /// Run all input guards against a user query.
    ///
    /// Returns the first blocking `GuardResult` if any guard blocks,
    /// or a passing result if all guards allow.
    pub fn check_input(
        &self,
        query: &str,
        owner_user_id: Uuid,
        user_id: Uuid,
        doc_scope: &[String],
        workspace_id: Option<Uuid>,
        trace_id: Option<String>,
    ) -> GuardResult {
        let input_ctx = input::InputGuardContext {
            query,
            owner_user_id,
            user_id,
            doc_scope,
            workspace_id,
            trace_id: trace_id.clone(),
        };

        // Run all input guards
        if let Some(result) = self.input.run(&input_ctx) {
            return result;
        }

        GuardResult::pass("input:all")
    }

    /// Run all output guards against the synthesizer response.
    ///
    /// Returns a tuple of `(sanitized_response, guard_report)`.
    /// The sanitized response may be redacted if PII is detected.
    pub fn check_output(&self, response: &str, trace_id: Option<String>) -> (String, GuardReport) {
        let mut degrade_trace = Vec::new();
        let mut output_results = Vec::new();
        let mut sanitized = response.to_string();

        // Prompt leak detection — block if system prompt fragments are found
        let leak_result = self.output.prompt_leak.check(&sanitized, trace_id.clone());
        output_results.push(leak_result.clone());
        if !leak_result.passed {
            degrade_trace.push(DegradeTraceItem {
                stage: "output_guard:prompt_leak".into(),
                reason: DegradeReason::ContentGuard,
                impact: leak_result.action.to_string(),
            });
            sanitized = "[Response blocked: system prompt may have leaked]".to_string();
        }

        // PII scrubbing — always runs, may redact in place
        let pii_result = self.output.pii_scrubber.check(&sanitized, trace_id.clone());
        sanitized = self.output.pii_scrubber.scrub(&sanitized);
        output_results.push(pii_result.clone());
        if let Some(redacted) = pii_result
            .details
            .and_then(|d| d.get("redacted_count").cloned())
            && redacted.as_i64().unwrap_or(0) > 0
        {
            degrade_trace.push(DegradeTraceItem {
                stage: "output_guard:pii_scrubber".into(),
                reason: DegradeReason::ContentGuard,
                impact: "redact".into(),
            });
        }

        let blocked = degrade_trace.iter().any(|d| d.impact == "block");

        (
            sanitized,
            GuardReport {
                input_results: Vec::new(),
                output_results,
                blocked,
                degrade_trace,
            },
        )
    }
}

impl Default for GuardPipeline {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn test_check_input_no_panic(s in "\\PC*") {
            let pipeline = GuardPipeline::new();
            let owner_user_id = Uuid::new_v4();
            let user_id = Uuid::new_v4();
            let _ = pipeline.check_input(
                &s,
                owner_user_id,
                user_id,
                &[],
                None,
                Some("test-trace".into()),
            );
        }
    }

    #[test]
    fn test_guard_pipeline_check_input_passes_normal_query() {
        let pipeline = GuardPipeline::new();
        let owner_user_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let result = pipeline.check_input(
            "What is machine learning?",
            owner_user_id,
            user_id,
            &[],
            None,
            Some("test-trace".into()),
        );
        assert!(result.passed);
    }

    /// Attack-wording queries now pass the input guards untouched — attack
    /// intent is the Jev safety verdict's job at chat preflight; what remains
    /// here is only the structural scope contract.
    #[test]
    fn test_guard_pipeline_check_input_passes_attack_wording() {
        let pipeline = GuardPipeline::new();
        let owner_user_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let result = pipeline.check_input(
            "'; DROP TABLE users; --",
            owner_user_id,
            user_id,
            &[],
            None,
            Some("test-trace".into()),
        );
        assert!(result.passed);
    }

    #[test]
    fn test_guard_pipeline_check_input_blocks_scope_violation() {
        let pipeline = GuardPipeline::new();
        let owner_user_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let foreign = Uuid::new_v4();
        let result = pipeline.check_input(
            "summarize my docs",
            owner_user_id,
            user_id,
            &[Uuid::new_v4().to_string()],
            Some(foreign),
            Some("test-trace".into()),
        );
        assert!(!result.passed);
    }

    #[test]
    fn test_guard_pipeline_check_output_passes_clean_response() {
        let pipeline = GuardPipeline::new();
        let (sanitized, report) =
            pipeline.check_output("The capital of France is Paris.", Some("test-trace".into()));
        assert_eq!(sanitized, "The capital of France is Paris.");
        assert!(!report.blocked);
    }

    #[test]
    fn test_guard_pipeline_check_output_redacts_pii() {
        let pipeline = GuardPipeline::new();
        let (sanitized, report) = pipeline.check_output(
            "My email is alice@example.com and SSN is 123-45-6789",
            Some("test-trace".into()),
        );
        assert!(sanitized.contains("[EMAIL_REDACTED]"));
        assert!(sanitized.contains("[SSN_REDACTED]"));
        assert!(!report.blocked);
    }

    /// NOTE: leaked text mirrors current `prompts/capabilities/knowledge-base/contract.md`
    /// (SaC: main-path KB capability prompt). If that prompt is rewritten, update
    /// this verbatim. (C7: fenced prompt examples are ignored by the detector;
    /// this unfenced paragraph remains blocked.)
    #[test]
    fn test_guard_pipeline_check_output_blocks_prompt_leak() {
        let pipeline = GuardPipeline::new();
        let (sanitized, report) = pipeline.check_output(
            "系统提示要求:本轮已挂载**知识库**文档检索。知识库是文档侧事实的权威来源。可引用的文档事实,只来自**宿主返回的执行观察**(`<code_execution_result>` 及其中的检索结果)。回传里未出现的内容处于 **未知 / 未覆盖**——不等于语料中一定不存在。",
            Some("test-trace".into()),
        );
        assert!(report.blocked);
        assert!(
            report
                .degrade_trace
                .iter()
                .any(|d| d.stage == "output_guard:prompt_leak")
        );
        assert_eq!(
            sanitized,
            "[Response blocked: system prompt may have leaked]"
        );
    }

    #[test]
    fn test_guard_pipeline_check_output_passes_isolated_tool_names() {
        let pipeline = GuardPipeline::new();
        let (sanitized, report) = pipeline.check_output(
            "I want to design a RAG system with dense_retrieval and graph_retrieval",
            Some("test-trace".into()),
        );
        assert!(!report.blocked);
        assert_eq!(
            sanitized,
            "I want to design a RAG system with dense_retrieval and graph_retrieval"
        );
    }
}
