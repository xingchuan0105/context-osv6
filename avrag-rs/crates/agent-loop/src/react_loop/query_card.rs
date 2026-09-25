//! 题型卡（query-card）结构化埋点机制（2026-08-03）。
//!
//! Pre-loop 一次 `json_mode` 调用把当前查询分类为
//! `calculation / rag_fact / table_count / chitchat / other` 并声明
//! `required_actions`（SDK 原语 id 列表）。卡缺省 = 埋点不激活：
//! 通用证据闸（`exit_policy::has_retrieval_observation`）仍然生效。
//!
//! 边界：这是纯结构埋点，不是语义裁判（决策②）。闸只做「计数」：
//! 零 Ok 回传 / 必做动作缺失，才在 DirectAnswer 接受点放行或拦截；
//! coverage / 语义充分性仍归 skill + model（AGENTS.md stop-decision）。

use std::collections::HashSet;

use avrag_llm::{ChatMessage, LlmClient};
use contracts::ToolResult;
use serde::{Deserialize, Serialize};

use super::config::ModeConfig;

/// 题型 v1（4+1 类，决策③）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuestionType {
    Calculation,
    RagFact,
    TableCount,
    Chitchat,
    /// 宽容解析：未知字符串一律落到 `other`（先例 answer_contract/parse.rs）。
    #[serde(other)]
    Other,
}

impl Default for QuestionType {
    fn default() -> Self {
        QuestionType::Other
    }
}

impl QuestionType {
    pub fn as_str(&self) -> &'static str {
        match self {
            QuestionType::Calculation => "calculation",
            QuestionType::RagFact => "rag_fact",
            QuestionType::TableCount => "table_count",
            QuestionType::Chitchat => "chitchat",
            QuestionType::Other => "other",
        }
    }
}

/// 题型卡：`question_type` + 本次查询必须完成的 SDK 动作列表。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct QueryCard {
    pub question_type: QuestionType,
    pub required_actions: Vec<String>,
}

impl Default for QueryCard {
    fn default() -> Self {
        Self {
            question_type: QuestionType::Other,
            required_actions: Vec::new(),
        }
    }
}

/// 宽容解析（答案契约 parse.rs 先例）：剥 json fence 后直接反序列化，
/// 未知 type → `other`，缺字段 → 默认。
pub fn parse_query_card(raw: &str) -> Option<QueryCard> {
    let stripped = super::json_fence::strip_json_fence(raw);
    serde_json::from_str::<QueryCard>(&stripped).ok()
}

impl QueryCard {
    /// 过滤 `required_actions`：
    /// 1. 未知动作（不在 `contracts::sdk_primitives` 注册表）→ 丢弃。
    /// 2. 已知但未挂载（不在 `mode.sdk_primitives`）→ 丢弃（未挂载的动作
    ///    要求无意义——沙箱里根本不可达）。
    /// 返回清洗后的卡。清洗后的空 `required_actions` 即「无必做动作」。
    ///
    /// Dual (KB + web mounted) then always includes `web` — product rule:
    /// hanging search means at least one Ok web observation before handoff.
    pub fn validate(&self, mode: &ModeConfig) -> QueryCard {
        let mounted: HashSet<&str> = mode.sdk_primitives.iter().map(|s| s.as_str()).collect();
        let required_actions = self
            .required_actions
            .iter()
            .filter(|a| {
                contracts::sdk_primitives::primitive(a).is_some() && mounted.contains(a.as_str())
            })
            .cloned()
            .collect();
        let card = QueryCard {
            question_type: self.question_type,
            required_actions,
        };
        enforce_dual_web_required(card, mode)
    }
}

/// True when both knowledge-base retrieval and web are mounted (dual product).
pub fn is_dual_capability(mode: &ModeConfig) -> bool {
    let has_web = mode.sdk_primitives.iter().any(|p| p == "web");
    let has_kb = mode
        .sdk_primitives
        .iter()
        .any(|p| matches!(p.as_str(), "lexical" | "grep"));
    has_web && has_kb
}

/// Product: dual always requires Ok `web` (host injects even if the card LLM
/// only listed corpus actions). No-op when web is not mounted.
pub fn enforce_dual_web_required(mut card: QueryCard, mode: &ModeConfig) -> QueryCard {
    if !is_dual_capability(mode) {
        return card;
    }
    if !card.required_actions.iter().any(|a| a == "web") {
        card.required_actions.push("web".to_string());
    }
    card
}

/// Pre-loop card for dual when the LLM card call fails: still activate the web
/// structural gate (empty type + required `web`).
pub fn dual_fallback_card(mode: &ModeConfig) -> Option<QueryCard> {
    if !is_dual_capability(mode) {
        return None;
    }
    Some(enforce_dual_web_required(QueryCard::default(), mode))
}

/// 原语 id → ToolResult.tool 名的别名表。SDK 方法名（`web`/`history`/`save`…）
/// 与桥接层落盘的 ToolResult.tool（`web_search`/`conversation_history_load`/
/// `session_fs_save`…）不一致，`deps.rs::SacHostBridge::call` 逐项映射。
fn action_tool_aliases(action: &str) -> &[&'static str] {
    match action {
        "calculator" => &["calculator"],
        "weather_query" => &["weather_query"],
        "user_context" => &["user_context"],
        "web" => &["web_search"],
        "fetch" => &["web_fetch"],
        "history" => &["conversation_history_load"],
        "user_profile" => &["user_profile_load"],
        "save" => &["session_fs_save"],
        "load" => &["session_fs_load"],
        // 检索原语：runtime 桥接按能力命名，别名表覆盖主要形态。
        "lexical" => &["lexical_retrieval", "lexical"],
        "grep" => &["doc_grep", "grep"],
        "route" => &["route"],
        "facet" => &["facet"],
        "judge" => &["judge"],
        "read" => &["doc_read", "read"],
        // §3.5 run-local ops + §4 stage node: bridge records them under the
        // canonical method name (no ToolResult.tool alias needed).
        "ledger" => &["ledger"],
        "note" => &["note"],
        "answer" => &["answer"],
        "stage_document" => &["stage_document"],
        _ => &[],
    }
}

/// 必做动作是否已有对应的 Ok ToolResult（按 tool 名匹配，决策⑤格式）。
/// 未知原语（validate 之后不该出现）或空别名 → 未满足。
pub fn required_action_satisfied(action: &str, tool_results: &[ToolResult]) -> bool {
    let aliases = action_tool_aliases(action);
    if aliases.is_empty() {
        return false;
    }
    tool_results
        .iter()
        .any(|r| r.status == contracts::ToolStatus::Ok && aliases.contains(&r.tool.as_str()))
}

/// Whether any tool_result row matches the action's tool aliases (any status).
pub fn required_action_attempted(action: &str, tool_results: &[ToolResult]) -> bool {
    let aliases = action_tool_aliases(action);
    if aliases.is_empty() {
        return false;
    }
    tool_results
        .iter()
        .any(|r| aliases.contains(&r.tool.as_str()))
}

/// 系统提示（prompts/pipeline/query-card.system.md，第三人称事实化题型定义）。
const QUERY_CARD_SYSTEM_PROMPT: &str =
    include_str!("../../../../prompts/pipeline/query-card.system.md");

/// 联网-only 极简题卡（无知识库面；禁止 lexical/grep）。
const QUERY_CARD_SEARCH_SYSTEM_PROMPT: &str =
    include_str!("../../../../prompts/pipeline/query-card-search.system.md");

/// Parse-error 回贴修复提示（prompts/pipeline/query-card-repair.md，`{parse_error}` 占位）。
const QUERY_CARD_REPAIR_PROMPT: &str =
    include_str!("../../../../prompts/pipeline/query-card-repair.md");

/// Which pre-loop query-card profile to use for this mode's mounted SDK surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueryCardProfile {
    /// Pure chat (BASE only): no pre-loop card.
    Off,
    /// Search capability only: minimal card (web/fetch + base tools).
    SearchMinimal,
    /// RAG only or dual: full card (corpus + optional web when dual).
    Full,
}

/// Derive profile from mounted `mode.sdk_primitives` (capability-facing truth).
pub fn query_card_profile(mode: &ModeConfig) -> QueryCardProfile {
    let has_web = mode.sdk_primitives.iter().any(|p| p == "web");
    let has_kb = mode
        .sdk_primitives
        .iter()
        .any(|p| matches!(p.as_str(), "lexical" | "grep"));
    match (has_kb, has_web) {
        (false, false) => QueryCardProfile::Off,
        (false, true) => QueryCardProfile::SearchMinimal,
        _ => QueryCardProfile::Full,
    }
}

/// Pre-loop 题型卡调用：一次 `json_mode`（deepseek 真下发 json_object），
/// 失败做一次「parse error 回贴」免费重试（heavytail/src/llm.rs:66-103 范式），
/// 再失败 → `None`（卡缺省 = 埋点不激活，优雅降级）。
///
/// **Profile**: pure chat → always `None` (no LLM call). Search-only → minimal
/// prompt. RAG/dual → full prompt. Actions are still `validate`d against mounts.
///
/// 该调用不占迭代预算；usage 计入调用方 telemetry（ReActIterationRecord 通道）。
pub async fn fetch_query_card(
    llm: &LlmClient,
    mode: &ModeConfig,
    query: &str,
) -> Option<QueryCard> {
    let profile = query_card_profile(mode);
    let system = match profile {
        QueryCardProfile::Off => return None,
        QueryCardProfile::SearchMinimal => QUERY_CARD_SEARCH_SYSTEM_PROMPT,
        QueryCardProfile::Full => QUERY_CARD_SYSTEM_PROMPT,
    };
    let temperature = mode.temperature.unwrap_or(0.4);
    let messages = vec![
        ChatMessage::system(system),
        ChatMessage::user(query),
    ];
    let response = llm
        .complete_json_mode(&messages, Some(temperature))
        .await
        .ok()?;
    match parse_query_card(&response.content) {
        Some(card) => Some(card),
        None => {
            // 一次免费纠错轮：把 parse error 回贴给模型要求重发。
            let first_err = serde_json::from_str::<serde_json::Value>(
                &super::json_fence::strip_json_fence(&response.content),
            )
            .err()
            .map(|e| e.to_string())
            .unwrap_or_else(|| "response was not valid JSON".to_string());
            let repair_user = QUERY_CARD_REPAIR_PROMPT.replace("{parse_error}", &first_err);
            let repair_messages = vec![
                ChatMessage::system(system),
                ChatMessage::assistant(&response.content),
                ChatMessage::user(repair_user),
            ];
            let repaired = llm
                .complete_json_mode(&repair_messages, Some(temperature))
                .await
                .ok()?;
            parse_query_card(&repaired.content)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base_mode() -> ModeConfig {
        super::super::config::load_mode_config("rag").unwrap()
    }

    #[test]
    fn parses_valid_card() {
        let raw = r#"{ "question_type": "calculation", "required_actions": ["calculator"] }"#;
        let card = parse_query_card(raw).expect("valid card");
        assert_eq!(card.question_type, QuestionType::Calculation);
        assert_eq!(card.required_actions, vec!["calculator".to_string()]);
    }

    #[test]
    fn unknown_type_falls_back_to_other() {
        let raw = r#"{ "question_type": "poetry_reading", "required_actions": [] }"#;
        let card = parse_query_card(raw).expect("lenient card");
        assert_eq!(card.question_type, QuestionType::Other);
    }

    #[test]
    fn missing_fields_default() {
        let raw = r#"{ "question_type": "table_count" }"#;
        let card = parse_query_card(raw).expect("defaulted card");
        assert_eq!(card.question_type, QuestionType::TableCount);
        assert!(card.required_actions.is_empty());
    }

    #[test]
    fn empty_raw_is_none() {
        assert!(parse_query_card("").is_none());
        assert!(parse_query_card("not json").is_none());
    }

    #[test]
    fn validates_against_registry_and_mounted() {
        let mut mode = base_mode();
        mode.sdk_primitives = super::super::sdk_primitives_for_caps(true, false)
            .iter()
            .map(|s| s.to_string())
            .collect();
        let card = QueryCard {
            question_type: QuestionType::RagFact,
            required_actions: vec![
                "lexical".to_string(),
                "calculator".to_string(),
                "web".to_string(),
                "not_a_real_action".to_string(),
            ],
        };
        let cleaned = card.validate(&mode);
        // lexical / calculator 均已挂载（BASE+RAG 组）；web 仅 SEARCH 组未挂载；
        // 未知动作丢弃。
        assert!(cleaned.required_actions.contains(&"lexical".to_string()));
        assert!(cleaned.required_actions.contains(&"calculator".to_string()));
        assert!(!cleaned.required_actions.contains(&"web".to_string()));
        assert!(!cleaned.required_actions.contains(&"not_a_real_action".to_string()));
    }

    #[test]
    fn dual_validate_injects_web_even_when_card_omits_it() {
        let mut mode = base_mode();
        mode.sdk_primitives = super::super::sdk_primitives_for_caps(true, true)
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert!(is_dual_capability(&mode));
        let card = QueryCard {
            question_type: QuestionType::RagFact,
            required_actions: vec!["lexical".to_string()],
        };
        let cleaned = card.validate(&mode);
        assert!(cleaned.required_actions.contains(&"lexical".to_string()));
        assert!(
            cleaned.required_actions.contains(&"web".to_string()),
            "dual product rule: host injects web: {:?}",
            cleaned.required_actions
        );
    }

    #[test]
    fn dual_fallback_card_requires_web() {
        let mut mode = base_mode();
        mode.sdk_primitives = super::super::sdk_primitives_for_caps(true, true)
            .iter()
            .map(|s| s.to_string())
            .collect();
        let card = dual_fallback_card(&mode).expect("dual fallback");
        assert_eq!(card.required_actions, vec!["web".to_string()]);
        let mut rag_only = base_mode();
        rag_only.sdk_primitives = super::super::sdk_primitives_for_caps(true, false)
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert!(dual_fallback_card(&rag_only).is_none());
    }

    #[test]
    fn unmounted_actions_are_dropped_when_primitives_empty() {
        let mode = base_mode(); // load_mode_config → sdk_primitives 为空
        let card = QueryCard {
            question_type: QuestionType::Calculation,
            required_actions: vec!["calculator".to_string()],
        };
        assert!(card.validate(&mode).required_actions.is_empty());
    }

    #[test]
    fn required_action_satisfied_matches_by_tool_name() {
        let ok_calculator = ToolResult {
            tool: "calculator".into(),
            version: "1".into(),
            status: contracts::ToolStatus::Ok,
            data: Some(serde_json::json!({"result": 42})),
            trace: None,
        };
        let ok_web = ToolResult {
            tool: "web_search".into(),
            version: "1".into(),
            status: contracts::ToolStatus::Ok,
            data: Some(serde_json::json!({"results": []})),
            trace: None,
        };
        let err_calculator = ToolResult {
            tool: "calculator".into(),
            version: "1".into(),
            status: contracts::ToolStatus::Error,
            data: None,
            trace: None,
        };
        assert!(required_action_satisfied("calculator", &[ok_calculator.clone()]));
        assert!(required_action_satisfied("web", &[ok_web.clone()]));
        assert!(!required_action_satisfied("calculator", &[ok_web]));
        assert!(!required_action_satisfied("calculator", &[err_calculator]));
        assert!(!required_action_satisfied("calculator", &[]));
    }

    #[test]
    fn profile_off_for_pure_base_primitives() {
        let mut mode = base_mode();
        mode.sdk_primitives = super::super::sdk_primitives_for_caps(false, false)
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(query_card_profile(&mode), QueryCardProfile::Off);
    }

    #[test]
    fn profile_search_minimal_when_only_web() {
        let mut mode = base_mode();
        mode.sdk_primitives = super::super::sdk_primitives_for_caps(false, true)
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(query_card_profile(&mode), QueryCardProfile::SearchMinimal);
        assert!(!mode.sdk_primitives.iter().any(|p| p == "lexical"));
    }

    #[test]
    fn profile_full_when_rag_or_dual() {
        let mut rag = base_mode();
        rag.sdk_primitives = super::super::sdk_primitives_for_caps(true, false)
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(query_card_profile(&rag), QueryCardProfile::Full);

        let mut dual = base_mode();
        dual.sdk_primitives = super::super::sdk_primitives_for_caps(true, true)
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(query_card_profile(&dual), QueryCardProfile::Full);
        assert!(dual.sdk_primitives.iter().any(|p| p == "lexical"));
        assert!(dual.sdk_primitives.iter().any(|p| p == "web"));
    }
}
