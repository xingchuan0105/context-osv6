//! 资料主题分组（NotebookLM「按主题自动为来源加标签」对应物）。
//!
//! 分组依据 = 每篇文档已编译的 `doc_facet` 六轴标签（p ≥ 0.7，按 p 降序至多
//! 12 签），文件名仅作组名措辞素材。一次 quick-chat lane 调用产出严格行格式
//! `组名: doc_id, doc_id, …`，由 [`parse_source_groups`] 解析校验后写入
//! `workspaces.source_groups`（迁移 0101）。

use std::collections::{BTreeMap, HashSet};

use app_billing::BillingContext;
use app_core::StorageContext;
use avrag_llm::{ChatMessage, LlmClient, TenantContext};
use common::AppError;
use contracts::auth_runtime::AuthContext;
use contracts::documents::DocumentStatus;
use contracts::workspaces::{SourceGroup, SourceGroupsResponse};
use uuid::Uuid;

use crate::document_context::DocumentContext;

/// 标签正例截止：与 route 侧软匹配的直觉一致——p<0.7 的标签只是「沾边」，
/// 喂给分组只会稀释聚类信号。
const LABEL_MIN_P: f64 = 0.7;
/// 每篇文档喂给模型的标签上限（doc_facet 至多 34 行/篇，截断取最强信号）。
const LABELS_PER_DOC: usize = 12;
/// 分组输入规模护栏：标题+标签行 × 文档数须落在一个 flash 调用的上下文内。
const MAX_GROUPABLE_DOCS: usize = 500;

const PROMPT: &str = include_str!("../../../prompts/capabilities/source-grouping.md");

/// 解析「组名: id1, id2, …」行格式。同名组归并、未知 id 丢弃。
/// 不做覆盖率兜底——兜底与否由调用方决定。
fn parse_group_lines(raw: &str, valid_ids: &HashSet<String>) -> Vec<(String, Vec<String>)> {
    let mut groups: Vec<(String, Vec<String>)> = Vec::new();
    for line in raw.lines() {
        let line = line.trim().trim_start_matches("```").trim();
        if line.is_empty() {
            continue;
        }
        let Some((label, ids_part)) = line
            .split_once(':')
            .or_else(|| line.split_once('：'))
        else {
            continue;
        };
        let label = label.trim().trim_matches('"').trim_matches('*').trim();
        if label.is_empty() {
            continue;
        }
        let ids: Vec<String> = ids_part
            .split(|c: char| c == ',' || c == '，' || c == '、' || c.is_whitespace())
            .map(str::trim)
            .filter(|id| !id.is_empty() && valid_ids.contains(*id))
            .map(str::to_string)
            .collect();
        if ids.is_empty() {
            continue;
        }
        if let Some((_, existing)) = groups.iter_mut().find(|(l, _)| l == label) {
            for id in ids {
                if !existing.contains(&id) {
                    existing.push(id);
                }
            }
        } else {
            groups.push((label.to_string(), ids));
        }
    }
    groups
}

/// 解析行格式并补齐覆盖：未被模型归组的有效 id 收进末位兜底组。
/// 「模型一行都没产出」的判空由调用方走 [`parse_group_lines`]，不在此处。
pub fn parse_source_groups(
    raw: &str,
    valid_ids: &HashSet<String>,
    fallback_label: &str,
) -> Vec<SourceGroup> {
    let mut groups = parse_group_lines(raw, valid_ids);
    let covered: HashSet<&String> = groups.iter().flat_map(|(_, ids)| ids.iter()).collect();
    let uncovered: Vec<String> = valid_ids
        .iter()
        .filter(|id| !covered.contains(id))
        .cloned()
        .collect();
    if !uncovered.is_empty() {
        groups.push((fallback_label.to_string(), uncovered));
    }
    groups
        .into_iter()
        .map(|(label, doc_ids)| SourceGroup { label, doc_ids })
        .collect()
}

fn grouping_input_lines(
    documents: &[common::Document],
    labels: &BTreeMap<Uuid, Vec<String>>,
) -> (String, HashSet<String>) {
    let mut valid = HashSet::new();
    let mut lines = String::new();
    for doc in documents {
        valid.insert(doc.id.clone());
        let Ok(uuid) = Uuid::parse_str(&doc.id) else {
            continue;
        };
        let tags = labels.get(&uuid).map(|v| v.join(", ")).unwrap_or_default();
        lines.push_str(&doc.id);
        lines.push('\t');
        lines.push_str(doc.file_name.trim());
        lines.push('\t');
        lines.push_str(&tags);
        lines.push('\n');
    }
    (lines, valid)
}

impl DocumentContext {
    /// 分组执行：标签→LLM→解析→计费→持久化。用户发起，走 quick-chat 价目。
    pub async fn group_workspace_sources(
        &self,
        auth: &AuthContext,
        storage: &StorageContext,
        billing: &BillingContext,
        llm: Option<&LlmClient>,
        workspace_id: &str,
    ) -> Result<SourceGroupsResponse, AppError> {
        let workspace_uuid = Uuid::parse_str(workspace_id)
            .map_err(|_| AppError::not_found("workspace_not_found", "workspace not found"))?;
        let store = storage.document_store().ok_or_else(|| {
            AppError::internal("document store is required for source grouping")
        })?;
        let llm = llm.ok_or_else(|| {
            AppError::internal("source_grouping_unavailable: quick-chat lane is not configured")
        })?;

        let documents: Vec<common::Document> = store
            .list_documents(auth, Some(workspace_uuid), None)
            .await?
            .into_iter()
            .filter(|doc| matches!(doc.status, DocumentStatus::Completed))
            .collect();
        if documents.is_empty() {
            return Ok(SourceGroupsResponse {
                groups: Vec::new(),
                generated_at: common::now_rfc3339(),
                model: String::new(),
            });
        }
        if documents.len() > MAX_GROUPABLE_DOCS {
            return Err(AppError::validation(
                "too_many_documents",
                format!("source grouping supports at most {MAX_GROUPABLE_DOCS} documents"),
            ));
        }

        let doc_uuids: Vec<Uuid> = documents
            .iter()
            .filter_map(|doc| Uuid::parse_str(&doc.id).ok())
            .collect();
        let mut labels: BTreeMap<Uuid, Vec<String>> = BTreeMap::new();
        for row in store.document_facet_labels(auth, &doc_uuids).await? {
            if row.p < LABEL_MIN_P {
                continue;
            }
            let entry = labels.entry(row.doc_id).or_default();
            if entry.len() < LABELS_PER_DOC {
                entry.push(format!("{}:{}", row.axis, row.label));
            }
        }

        let (lines, valid_ids) = grouping_input_lines(&documents, &labels);
        let messages = [
            ChatMessage::system(PROMPT),
            ChatMessage::user(lines),
        ];

        // 钱包预扣（quick_chat 价目）→ 调用 → 释放；实结由 usage_observer 记账。
        let est_in = (documents.len() as i64) * 80;
        let est_out = (documents.len() as i64) * 16 + 256;
        let hold = billing
            .place_usage_hold_for_estimate(auth, true, est_in, est_out)
            .await?;
        let mut client = llm.clone().with_feature("source_grouping").with_stage("grouping");
        if let Some(observer) = billing.usage_observer() {
            let owner = auth.user_id().into_uuid();
            let user = auth
                .actor_id()
                .map(|actor| actor.into_uuid())
                .unwrap_or(owner);
            client = client.with_observer(observer.clone(), TenantContext::new(owner, user));
        }
        let call = client.complete(&messages, Some(0.2)).await;
        if let Some((hold_id, hold_fen)) = hold {
            billing.release_usage_hold(auth, hold_id, hold_fen).await;
        }
        let response =
            call.map_err(|e| AppError::internal(format!("source grouping call failed: {e}")))?;

        // 模型一行有效输出都没有 → 调用失败（可重试），不硬造一个「全部塞其他」
        // 的假分组——那与用户要求的「组名由 AI 生成」相悖。部分漏归仍走兜底组。
        if parse_group_lines(response.text(), &valid_ids).is_empty() {
            return Err(AppError::internal(
                "source_grouping_empty: model returned no usable groups",
            ));
        }
        let groups = parse_source_groups(response.text(), &valid_ids, "其他");
        let payload = SourceGroupsResponse {
            groups,
            generated_at: common::now_rfc3339(),
            model: response.model.clone(),
        };
        let blob = serde_json::to_value(&payload).map_err(|e| AppError::internal(e.to_string()))?;
        store
            .save_workspace_source_groups(auth, workspace_uuid, Some(&blob))
            .await?;
        Ok(payload)
    }

    /// 已存分组（未分组过返回空负载；失效 doc_id 由调用侧按现文档集过滤）。
    pub async fn load_workspace_source_groups(
        &self,
        auth: &AuthContext,
        storage: &StorageContext,
        workspace_id: &str,
    ) -> Result<SourceGroupsResponse, AppError> {
        let workspace_uuid = Uuid::parse_str(workspace_id)
            .map_err(|_| AppError::not_found("workspace_not_found", "workspace not found"))?;
        let store = storage.document_store().ok_or_else(|| {
            AppError::internal("document store is required for source grouping")
        })?;
        let blob = store.workspace_source_groups(auth, workspace_uuid).await?;
        let Some(blob) = blob else {
            return Ok(SourceGroupsResponse {
                groups: Vec::new(),
                generated_at: String::new(),
                model: String::new(),
            });
        };
        serde_json::from_value(blob).map_err(|e| {
            AppError::internal(format!("stored source_groups blob is unreadable: {e}"))
        })
    }

    /// 清除分组，资料栏回到平铺列表。
    pub async fn clear_workspace_source_groups(
        &self,
        auth: &AuthContext,
        storage: &StorageContext,
        workspace_id: &str,
    ) -> Result<(), AppError> {
        let workspace_uuid = Uuid::parse_str(workspace_id)
            .map_err(|_| AppError::not_found("workspace_not_found", "workspace not found"))?;
        let store = storage.document_store().ok_or_else(|| {
            AppError::internal("document store is required for source grouping")
        })?;
        store
            .save_workspace_source_groups(auth, workspace_uuid, None)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(list: &[&str]) -> HashSet<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn parses_standard_lines() {
        let valid = ids(&["a", "b", "c", "d"]);
        let groups = parse_source_groups("访谈纪要: a, b\n市场报告: c, d", &valid, "其他");
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].label, "访谈纪要");
        assert_eq!(groups[0].doc_ids, vec!["a", "b"]);
        assert_eq!(groups[1].doc_ids, vec!["c", "d"]);
    }

    #[test]
    fn fullwidth_colon_and_separators_parse() {
        let valid = ids(&["a", "b", "c"]);
        let groups = parse_source_groups("组一：a、b\n组二: c", &valid, "其他");
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].doc_ids, vec!["a", "b"]);
    }

    #[test]
    fn unknown_ids_are_dropped() {
        let valid = ids(&["a"]);
        let groups = parse_source_groups("组: a, ghost-id, another", &valid, "其他");
        assert_eq!(groups[0].doc_ids, vec!["a"]);
    }

    #[test]
    fn same_label_lines_merge() {
        let valid = ids(&["a", "b"]);
        let groups = parse_source_groups("组: a\n组: b", &valid, "其他");
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].doc_ids, vec!["a", "b"]);
    }

    #[test]
    fn uncovered_docs_fall_into_fallback_group() {
        let valid = ids(&["a", "b", "z"]);
        let groups = parse_source_groups("组: a, b", &valid, "其他");
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[1].label, "其他");
        assert_eq!(groups[1].doc_ids, vec!["z"]);
    }

    #[test]
    fn fenced_output_and_chatter_lines_are_skipped() {
        let valid = ids(&["a", "b"]);
        let raw = "以下是分组结果：\n```\n组: a, b\n```";
        let groups = parse_source_groups(raw, &valid, "其他");
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].doc_ids, vec!["a", "b"]);
    }

    #[test]
    fn empty_output_yields_fallback_only() {
        let valid = ids(&["a"]);
        let groups = parse_source_groups("", &valid, "其他");
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].label, "其他");
    }
}
