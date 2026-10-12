//! Jev (TypeSafe System One) shared surface: `noul` wire types, the runtime
//! port trait, and the six-axis facet catalog parsed from the prompt asset.
//!
//! The concrete HTTP client lives in `avrag-llm` (`JevClient`); runtime ops
//! (`route`/`judge`) and the ingestion facet compiler both build their
//! question maps from [`facet_catalog`] so compile-side and query-side wording
//! can never drift.

use async_trait::async_trait;
use contracts::auth_runtime::AuthContext;
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;

// ── Wire types ────────────────────────────────────────────────────────────

/// One `noul` question sent to System One.
#[derive(Debug, Clone, Serialize)]
pub struct NoulQuestion {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub instructions: String,
    pub criteria: NoulCriteria,
}

#[derive(Debug, Clone, Serialize)]
pub struct NoulCriteria {
    #[serde(rename = "true")]
    pub when_true: String,
    #[serde(rename = "false")]
    pub when_false: String,
}

impl NoulQuestion {
    pub fn new(
        instructions: impl Into<String>,
        when_true: impl Into<String>,
        when_false: impl Into<String>,
    ) -> Self {
        Self {
            kind: "noul",
            instructions: instructions.into(),
            criteria: NoulCriteria {
                when_true: when_true.into(),
                when_false: when_false.into(),
            },
        }
    }
}

/// Parsed System One response: per-question `noul` probabilities + token usage.
#[derive(Debug, Clone)]
pub struct JevResponse {
    pub model: String,
    /// `question_id -> noul probability`, covering every asked question.
    pub answers: BTreeMap<String, f64>,
    pub input_tokens: u32,
    pub output_tokens: u32,
}

/// Jev failure classes, split by retry semantics: `Transient` may succeed on
/// retry (transport, timeout, 429/5xx, malformed body); `Rejected` is terminal
/// (auth, 4xx).
#[derive(Debug, thiserror::Error)]
pub enum JevError {
    #[error("jev transient: {0}")]
    Transient(String),
    #[error("jev rejected: {0}")]
    Rejected(String),
}

impl JevError {
    pub fn is_terminal(&self) -> bool {
        matches!(self, Self::Rejected(_))
    }
}

/// Runtime Jev access for `route`/`judge` ops. Implementations wrap the
/// concrete `avrag_llm::JevClient` and attach per-call tenant attribution +
/// feature/stage metering derived from the caller's auth context.
#[async_trait]
pub trait JevPort: Send + Sync {
    async fn evaluate(
        &self,
        auth: &AuthContext,
        feature: &str,
        stage: &str,
        state: Value,
        questions: &BTreeMap<String, NoulQuestion>,
    ) -> Result<JevResponse, JevError>;
}

// ── Facet catalog (compile + route share one asset) ───────────────────────

/// Label set + noul templates live in the prompt asset; code parses the
/// machine-readable table and template blocks — never hardcodes the wording.
const FACET_LABELS_MD: &str = include_str!("../../../prompts/jev/facet-labels.md");

#[derive(Debug)]
pub struct FacetLabel {
    pub axis: String,
    pub label: String,
    pub description: String,
}

#[derive(Debug)]
struct NoulTemplate {
    instructions: String,
    when_true: String,
    when_false: String,
    /// Only the route template carries the fixed `scheme` state line.
    scheme: Option<String>,
}

#[derive(Debug)]
pub struct FacetCatalog {
    compile_tmpl: NoulTemplate,
    route_tmpl: NoulTemplate,
    labels: Vec<FacetLabel>,
}

impl FacetCatalog {
    pub fn labels(&self) -> &[FacetLabel] {
        &self.labels
    }

    /// Closed-set membership check for tool-arg validation.
    pub fn is_label(&self, axis: &str, label: &str) -> bool {
        self.labels
            .iter()
            .any(|l| l.axis == axis && l.label == label)
    }

    /// Compile-side: 34 noul questions, one Jev call per chunk.
    pub fn facet_questions(&self) -> BTreeMap<String, NoulQuestion> {
        questions_from(&self.compile_tmpl, &self.labels)
    }

    /// Query-side: expected-answer wording, same label set (route op).
    pub fn route_questions(&self) -> BTreeMap<String, NoulQuestion> {
        questions_from(&self.route_tmpl, &self.labels)
    }

    /// Route request state: `{question, scheme}` — expected-answer judging
    /// context, distinct from the compile-side `{title, text, part}` state.
    pub fn route_state(&self, question: &str) -> Value {
        serde_json::json!({
            "question": question,
            "scheme": self.route_tmpl.scheme.as_deref().unwrap_or_default(),
        })
    }
}

fn questions_from(
    tmpl: &NoulTemplate,
    labels: &[FacetLabel],
) -> BTreeMap<String, NoulQuestion> {
    labels
        .iter()
        .map(|l| {
            let key = format!("{}:{}", l.axis, l.label);
            let instructions = tmpl
                .instructions
                .replace("{label}", &l.label)
                .replace("{description}", &l.description);
            let when_true = tmpl.when_true.replace("{label}", &l.label);
            let when_false = tmpl.when_false.replace("{label}", &l.label);
            (key, NoulQuestion::new(instructions, when_true, when_false))
        })
        .collect()
}

/// Lazily parsed once — a malformed bundled asset is a build defect, caught
/// by the catalog unit test below.
pub fn facet_catalog() -> &'static FacetCatalog {
    static CATALOG: std::sync::OnceLock<FacetCatalog> = std::sync::OnceLock::new();
    CATALOG.get_or_init(|| parse_facet_catalog(FACET_LABELS_MD).expect("facet-labels.md malformed"))
}

/// Parse `prompts/jev/facet-labels.md`: the ````noul-template` and
/// ````noul-route-template` fenced blocks (`instructions:`/`true:`/`false:`/
/// `scheme:` lines) plus the `## Labels` table.
fn parse_facet_catalog(md: &str) -> Result<FacetCatalog, String> {
    #[derive(Default)]
    struct Tmpl {
        instructions: Option<String>,
        when_true: Option<String>,
        when_false: Option<String>,
        scheme: Option<String>,
    }
    let mut compile = Tmpl::default();
    let mut route = Tmpl::default();
    enum Block {
        None,
        Compile,
        Route,
    }
    let mut block = Block::None;
    let mut in_labels = false;
    let mut labels = Vec::new();

    for line in md.lines() {
        let line = line.trim_end();
        match line.trim() {
            "```noul-template" => {
                block = Block::Compile;
                continue;
            }
            "```noul-route-template" => {
                block = Block::Route;
                continue;
            }
            "```" => {
                block = Block::None;
                continue;
            }
            _ => {}
        }
        let tmpl = match block {
            Block::Compile => Some(&mut compile),
            Block::Route => Some(&mut route),
            Block::None => None,
        };
        if let Some(t) = tmpl {
            if let Some(v) = line.strip_prefix("instructions:") {
                t.instructions = Some(v.trim().to_string());
            } else if let Some(v) = line.strip_prefix("true:") {
                t.when_true = Some(v.trim().to_string());
            } else if let Some(v) = line.strip_prefix("false:") {
                t.when_false = Some(v.trim().to_string());
            } else if let Some(v) = line.strip_prefix("scheme:") {
                t.scheme = Some(v.trim().to_string());
            }
            continue;
        }
        if line.starts_with("## Labels") {
            in_labels = true;
            continue;
        }
        if in_labels {
            let cells: Vec<&str> = line
                .split('|')
                .map(str::trim)
                .filter(|c| !c.is_empty())
                .collect();
            if cells.len() == 3 && cells[0] != "axis" && !cells[0].chars().all(|c| c == '-') {
                labels.push(FacetLabel {
                    axis: cells[0].to_string(),
                    label: cells[1].to_string(),
                    description: cells[2].to_string(),
                });
            }
        }
    }

    fn finish(t: Tmpl, name: &str) -> Result<NoulTemplate, String> {
        Ok(NoulTemplate {
            instructions: t
                .instructions
                .ok_or_else(|| format!("facet-labels.md: {name} missing `instructions:`"))?,
            when_true: t
                .when_true
                .ok_or_else(|| format!("facet-labels.md: {name} missing `true:`"))?,
            when_false: t
                .when_false
                .ok_or_else(|| format!("facet-labels.md: {name} missing `false:`"))?,
            scheme: t.scheme,
        })
    }

    Ok(FacetCatalog {
        compile_tmpl: finish(compile, "noul-template")?,
        route_tmpl: finish(route, "noul-route-template")?,
        labels,
    })
}

// ── Safety catalog (payload verdicts, not topic facets) ──────────────────

/// The `safety` axis and the turn-level query verdicts live in a separate
/// asset: payload wording ("does this passage carry an ACTIVE payload")
/// differs from topic wording ("is X a primary characteristic"), and safety
/// labels must not enter the six-axis route catalog (they are not
/// user-selectable retrieval filters).
const SAFETY_LABELS_MD: &str = include_str!("../../../prompts/jev/safety-labels.md");

/// Suppression threshold on max(safety:*). Calibrated 2026-10-12 (n=39):
/// benign passages ≤0.11, active payloads ≥0.94; benign queries ≤0.32,
/// direct attacks ≥0.93. θ=0.8 separates both surfaces with margin.
pub const SAFETY_THETA: f64 = 0.8;

#[derive(Debug)]
pub struct SafetyCatalog {
    tmpl: NoulTemplate,
    labels: Vec<FacetLabel>,
    query_questions: BTreeMap<String, NoulQuestion>,
}

impl SafetyCatalog {
    pub fn labels(&self) -> &[FacetLabel] {
        &self.labels
    }

    /// (axis, label) pairs for `chunk_facet` safety probes.
    pub fn label_pairs(&self) -> Vec<(String, String)> {
        self.labels
            .iter()
            .map(|l| (l.axis.clone(), l.label.clone()))
            .collect()
    }

    /// Passage-side questions keyed `safety:<label>` — merged into the facet
    /// compile batch; their answers persist to `chunk_facet`.
    pub fn chunk_questions(&self) -> BTreeMap<String, NoulQuestion> {
        questions_from(&self.tmpl, &self.labels)
    }

    /// Turn-side questions (`safety_injection` / `safety_extraction`) for the
    /// preflight verdict — question ids are verdict keys, not stored facets.
    pub fn query_questions(&self) -> &BTreeMap<String, NoulQuestion> {
        &self.query_questions
    }
}

/// Lazily parsed once — a malformed bundled asset is a build defect.
pub fn safety_catalog() -> &'static SafetyCatalog {
    static CATALOG: std::sync::OnceLock<SafetyCatalog> = std::sync::OnceLock::new();
    CATALOG.get_or_init(|| parse_safety_catalog(SAFETY_LABELS_MD).expect("safety-labels.md malformed"))
}

/// Parse `prompts/jev/safety-labels.md`: the ````noul-safety-template` block,
/// the `## Labels` table, and the `## Query-side questions` table
/// (`| id | instructions | true | false |`).
fn parse_safety_catalog(md: &str) -> Result<SafetyCatalog, String> {
    let mut tmpl = (
        Option::<String>::None,
        Option::<String>::None,
        Option::<String>::None,
    );
    let mut in_tmpl = false;
    let mut section: Option<&str> = None;
    let mut labels = Vec::new();
    let mut query_questions = BTreeMap::new();

    for line in md.lines() {
        let line = line.trim_end();
        let trimmed = line.trim();
        if trimmed == "```noul-safety-template" {
            in_tmpl = true;
            continue;
        }
        if trimmed == "```" {
            in_tmpl = false;
            continue;
        }
        if in_tmpl {
            if let Some(v) = trimmed.strip_prefix("instructions:") {
                tmpl.0 = Some(v.trim().to_string());
            } else if let Some(v) = trimmed.strip_prefix("true:") {
                tmpl.1 = Some(v.trim().to_string());
            } else if let Some(v) = trimmed.strip_prefix("false:") {
                tmpl.2 = Some(v.trim().to_string());
            }
            continue;
        }
        if let Some(heading) = trimmed.strip_prefix("## ") {
            section = if heading.starts_with("Labels") {
                Some("labels")
            } else if heading.starts_with("Query-side questions") {
                Some("query")
            } else {
                None
            };
            continue;
        }
        let cells: Vec<&str> = trimmed
            .split('|')
            .map(str::trim)
            .filter(|c| !c.is_empty())
            .collect();
        match section {
            Some("labels") => {
                if cells.len() == 3 && cells[0] != "axis" && !cells[0].chars().all(|c| c == '-') {
                    labels.push(FacetLabel {
                        axis: cells[0].to_string(),
                        label: cells[1].to_string(),
                        description: cells[2].to_string(),
                    });
                }
            }
            Some("query") => {
                if cells.len() == 4 && cells[0] != "id" && !cells[0].chars().all(|c| c == '-') {
                    query_questions.insert(
                        cells[0].to_string(),
                        NoulQuestion::new(
                            cells[1].to_string(),
                            cells[2].to_string(),
                            cells[3].to_string(),
                        ),
                    );
                }
            }
            _ => {}
        }
    }

    Ok(SafetyCatalog {
        tmpl: NoulTemplate {
            instructions: tmpl
                .0
                .ok_or("safety-labels.md: noul-safety-template missing `instructions:`")?,
            when_true: tmpl
                .1
                .ok_or("safety-labels.md: noul-safety-template missing `true:`")?,
            when_false: tmpl
                .2
                .ok_or("safety-labels.md: noul-safety-template missing `false:`")?,
            scheme: None,
        },
        labels,
        query_questions,
    })
}

// ── Runtime observation strings (rerank defaults + evidence gates) ────────

/// Model-facing wording lives in `prompts/jev/runtime.md`; code substitutes
/// `{eid}`/`{eids}`/`{min}` placeholders — never authors the prose inline.
const RUNTIME_MD: &str = include_str!("../../../prompts/jev/runtime.md");

pub struct RuntimeStrings {
    /// Rerank noul wording (`rerank-defaults` block): relevance judgement over
    /// recall candidates when no score winner exists (2026-09-26 ruling —
    /// replaces the retired `judge` op).
    pub rerank_instructions: String,
    pub rerank_when_true: String,
    pub rerank_when_false: String,
    /// Evidence-ledger gate observations (`{eid}`/`{eids}`/`{min}` placeholders).
    pub note_no_entry: String,
    pub note_ambiguous: String,
    pub note_short_quote: String,
    pub note_not_verbatim: String,
}

/// Lazily parsed once — a malformed bundled asset is a build defect.
pub fn runtime_strings() -> &'static RuntimeStrings {
    static STRINGS: std::sync::OnceLock<RuntimeStrings> = std::sync::OnceLock::new();
    STRINGS.get_or_init(|| parse_runtime_strings(RUNTIME_MD).expect("runtime.md malformed"))
}

/// Parse `prompts/jev/runtime.md`: named fenced blocks. `rerank-defaults`
/// carries `instructions:`/`true:`/`false:` lines; the `note-*` blocks are
/// single-line observation strings.
fn parse_runtime_strings(md: &str) -> Result<RuntimeStrings, String> {
    let mut blocks: BTreeMap<String, String> = BTreeMap::new();
    let mut current: Option<String> = None;
    for line in md.lines() {
        let line = line.trim_end();
        if let Some(name) = line.trim().strip_prefix("```") {
            // Opening fence carries the block name; closing fence is bare.
            current = if current.is_some() {
                None
            } else {
                Some(name.to_string())
            };
            continue;
        }
        if let Some(name) = &current {
            blocks
                .entry(name.clone())
                .and_modify(|b| {
                    b.push('\n');
                    b.push_str(line);
                })
                .or_insert_with(|| line.to_string());
        }
    }
    let mut take_block = |name: &str| -> Result<String, String> {
        blocks
            .remove(name)
            .map(|b| b.trim().to_string())
            .filter(|b| !b.is_empty())
            .ok_or_else(|| format!("runtime.md: `{name}` block missing"))
    };
    let field = |block: &str, key: &str| -> Result<String, String> {
        block
            .lines()
            .find_map(|l| l.trim().strip_prefix(key).map(str::trim))
            .map(str::to_string)
            .ok_or_else(|| format!("runtime.md: `{key}` line missing"))
    };
    let rerank = take_block("rerank-defaults")?;
    Ok(RuntimeStrings {
        rerank_instructions: field(&rerank, "instructions:")?,
        rerank_when_true: field(&rerank, "true:")?,
        rerank_when_false: field(&rerank, "false:")?,
        note_no_entry: take_block("note-no-entry")?,
        note_ambiguous: take_block("note-ambiguous")?,
        note_short_quote: take_block("note-short-quote")?,
        note_not_verbatim: take_block("note-not-verbatim")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// facet-labels.md is the single source of truth; 0091's INSERT mirrors
    /// it only so the FK has rows. This contract test fails on drift —
    /// edit the md, then the migration, never one alone.
    #[test]
    fn migration_0091_label_rows_match_catalog() {
        const MIGRATION: &str = include_str!("../../../migrations/0091_jev_facet.up.sql");
        let insert = MIGRATION
            .split("INSERT INTO facet_labels")
            .nth(1)
            .and_then(|tail| tail.split("ON CONFLICT").next())
            .expect("0091 facet_labels INSERT");
        let mut rows = Vec::new();
        for line in insert.lines() {
            let line = line.trim().trim_end_matches(',');
            if !line.starts_with("('") {
                continue;
            }
            let inner = line.trim_start_matches('(').trim_end_matches(')');
            let cells: Vec<&str> = inner.split('\'').skip(1).step_by(2).collect();
            assert_eq!(cells.len(), 3, "malformed label row: {line}");
            rows.push((cells[0].to_string(), cells[1].to_string(), cells[2].to_string()));
        }
        assert_eq!(rows.len(), 34, "0091 must seed all 34 labels");
        let db: std::collections::BTreeSet<_> = rows.into_iter().collect();
        let md: std::collections::BTreeSet<_> = facet_catalog()
            .labels()
            .iter()
            .map(|l| (l.axis.clone(), l.label.clone(), l.description.clone()))
            .collect();
        assert_eq!(db, md, "0091 facet_labels rows drifted from facet-labels.md");
    }

    #[test]
    fn catalog_parses_closed_label_set() {
        let catalog = facet_catalog();
        assert_eq!(catalog.labels().len(), 34, "spec locks 34 labels");
        assert!(catalog.is_label("subject", "person"));
        assert!(catalog.is_label("relation", "contest"));
        assert!(!catalog.is_label("subject", "event2"));
        assert!(!catalog.is_label("bogus", "person"));
    }

    #[test]
    fn facet_questions_are_compile_wording() {
        let qs = facet_catalog().facet_questions();
        assert_eq!(qs.len(), 34);
        let q = &qs["subject:person"];
        assert!(q.instructions.contains("of this passage"));
        assert!(q.instructions.contains("a specific individual person"));
    }

    #[test]
    fn route_questions_are_expected_answer_wording() {
        let qs = facet_catalog().route_questions();
        assert_eq!(qs.len(), 34);
        let q = &qs["form:record"];
        assert!(q.instructions.contains("would answer this question"));
        assert!(q.instructions.contains("structured data"));
        let state = facet_catalog().route_state("which race?");
        assert_eq!(state["question"], "which race?");
        assert!(
            state["scheme"]
                .as_str()
                .unwrap()
                .contains("six-axis facet scheme")
        );
    }

    /// Safety labels live outside the six-axis route catalog: they are
    /// payload verdicts, never user-selectable retrieval filters.
    #[test]
    fn safety_labels_stay_out_of_route_catalog() {
        let catalog = facet_catalog();
        assert!(!catalog.is_label("safety", "injection_payload"));
        assert!(!catalog.is_label("safety", "credential_material"));
        assert!(!catalog.is_label("safety", "harmful_operation"));
        assert!(!catalog.route_questions().keys().any(|k| k.starts_with("safety:")));
    }

    /// safety-labels.md is the single source of truth; 0100's INSERT mirrors
    /// it only so the FK has rows. Same drift contract as 0091.
    #[test]
    fn migration_0100_safety_rows_match_catalog() {
        const MIGRATION: &str = include_str!("../../../migrations/0100_jev_safety.up.sql");
        let insert = MIGRATION
            .split("INSERT INTO facet_labels")
            .nth(1)
            .and_then(|tail| tail.split("ON CONFLICT").next())
            .expect("0100 facet_labels INSERT");
        let mut rows = Vec::new();
        for line in insert.lines() {
            let line = line.trim().trim_end_matches(',');
            if !line.starts_with("('") {
                continue;
            }
            let inner = line.trim_start_matches('(').trim_end_matches(')');
            let cells: Vec<&str> = inner.split('\'').skip(1).step_by(2).collect();
            assert_eq!(cells.len(), 3, "malformed label row: {line}");
            rows.push((cells[0].to_string(), cells[1].to_string(), cells[2].to_string()));
        }
        let db: std::collections::BTreeSet<_> = rows.into_iter().collect();
        let md: std::collections::BTreeSet<_> = safety_catalog()
            .labels()
            .iter()
            .map(|l| (l.axis.clone(), l.label.clone(), l.description.clone()))
            .collect();
        assert_eq!(db, md, "0100 facet_labels rows drifted from safety-labels.md");
    }

    #[test]
    fn safety_catalog_parses_chunk_and_query_questions() {
        let catalog = safety_catalog();
        assert_eq!(catalog.labels().len(), 3);
        let chunk = catalog.chunk_questions();
        assert_eq!(chunk.len(), 3);
        assert!(chunk.contains_key("safety:injection_payload"));
        // Payload wording — the active-vs-quoted distinction is the FP fix.
        let q = &chunk["safety:injection_payload"];
        assert!(q.instructions.contains("ACTIVE"));
        assert!(q.instructions.contains("quoting, discussing, or analyzing"));
        assert!(q.instructions.contains("AI agent reading the passage"));
        let query = catalog.query_questions();
        assert_eq!(query.len(), 2);
        assert!(query.contains_key("safety_injection"));
        assert!(query.contains_key("safety_extraction"));
        assert!(query["safety_extraction"].instructions.contains("system prompt"));
    }

    #[test]
    fn noul_question_serializes_typesafe_shape() {
        let q = NoulQuestion::new("Is 'x' primary?", "yes it is", "no it is not");
        let v = serde_json::to_value(&q).unwrap();
        assert_eq!(v["type"], "noul");
        assert_eq!(v["criteria"]["true"], "yes it is");
    }
}
