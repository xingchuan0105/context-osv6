//! Retrieval-intent classification (D5, plan
//! `docs/plans/2026-10-11-retrieval-degradation-status-events.md`).
//!
//! Host-side deterministic gate — same philosophy as PackGate: structure over
//! model self-report. Only a confident whole-document ask on exactly one
//! mounted doc short-circuits to the fixed read path; every other shape falls
//! through to the Lead + worker waves unchanged (no regression on ambiguity).

use super::plan_context::DocScopeSummary;

/// What the host decided this retrieval leg is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RetrievalIntent {
    /// Whole-document understanding on a single mounted doc. Payload = doc_id
    /// for the deterministic `doc_read` window walk (skips route/facet).
    DocDigest(String),
    /// Everything else → existing Lead plan + worker SaC path.
    General,
}

/// Digest verbs: standalone coverage asks. With exactly one mounted doc these
/// mean "the doc" unless the query scopes itself elsewhere (guards below).
const DIGEST_VERB: &[&str] = &[
    "总结", "概括", "归纳", "梳理", "概述", "综述", "摘要", "提要", "梗概", "summar", "overview",
    "tl;dr", "tl dr", "gist",
];

/// Document references — the ask points at "the document" itself.
const DOC_REF: &[&str] = &[
    "这篇文章", "这篇文档", "这篇论文", "这篇报告", "这篇pdf", "这份文档", "这份文件", "这份资料",
    "这份报告", "这个文档", "这个文件", "这个资料", "这个pdf", "本文档", "本文", "该文档", "该文件",
    "该文章", "此文档", "此文件", "此文", "这篇", "这份", "这个文档", "this document", "this doc",
    "this paper", "this article", "this file", "this report", "this pdf", "the document", "the doc",
    "the paper", "the file", "the pdf", "the report",
];

/// Coverage-shaped asks — "what does it say", never a pinpoint term lookup.
/// Bare "什么/what" is NOT here on purpose: "X 是什么" is a point-fact shape
/// and stays on the worker path.
const COVERAGE_ASK: &[&str] = &[
    "讲什么", "讲了什么", "讲的是什么", "讲的是啥", "讲了啥", "讲了些", "说了什么", "说什么",
    "写了什么", "写什么", "介绍什么", "介绍了什么", "讨论什么", "围绕什么", "谈的是什么",
    "聊了什么", "主要内容", "大意", "主题", "主旨", "核心内容", "要点", "讲哪些", "讲了哪些",
    "涵盖什么", "覆盖什么", "关于什么", "内容涵盖", "内容包含", "what does it say",
    "what does this say", "what is this about", "what's this about", "what's it about",
    "walk me through", "high level", "high-level", "key points", "main points", "main idea",
    // Loose en asks — each requires DOC_REF alongside; alone they would
    // catch scoped or off-doc asks.
    "about", " say", "discuss", "cover",
];

/// Plural scope markers — the ask spans more than the one mounted doc.
const PLURAL_SCOPE: &[&str] = &[
    "两篇", "三篇", "多篇", "几篇", "每篇", "所有文档", "全部文档", "这些文档", "所有文件",
    "全部文件", "每个文档", "每个文件", "all documents", "each document", "every document",
    "all files", "each file", "all papers", "multiple documents",
];

/// Pinpoint locators — a specific region, not whole-doc coverage.
const PINPOINT: &[&str] = &[
    "第几页", "哪一页", "哪页", "哪一章", "哪一节", "在哪", "哪里", "何处", "什么位置",
    "figure", "fig.", "table ", "page ", "section ",
];

/// 第N章/节/页/段 — numbered-region asks are pinpoint, not coverage.
fn has_numbered_region(q: &str) -> bool {
    q.contains('第')
        && ["章", "节", "页", "段", "部分", "条"]
            .iter()
            .any(|s| q.contains(s))
}

/// Conversation-scoped summary asks — "总结一下我们的讨论" is not a doc ask.
const CONVERSATION_SCOPE: &[&str] = &[
    "我们的对话", "我们的讨论", "聊天记录", "对话记录", "刚才的讨论", "上面的讨论", "之前的讨论",
    "这轮对话", "这次对话", "this conversation", "our conversation", "our discussion", "chat history",
];

/// Classify the turn. Conservative by construction: the digest path only
/// engages when every gate agrees, and a false positive still reads the doc
/// the user mounted (complete evidence), so the worst case is more context —
/// never missing evidence.
pub fn classify(query: &str, rag_active: bool, doc_scope: &[DocScopeSummary]) -> RetrievalIntent {
    if !rag_active || doc_scope.len() != 1 {
        return RetrievalIntent::General;
    }
    let q = query.trim();
    if q.is_empty() {
        return RetrievalIntent::General;
    }
    let ql = q.to_lowercase();
    let has = |cues: &[&str]| cues.iter().any(|c| ql.contains(&c.to_lowercase()));

    if has(PLURAL_SCOPE) || has(CONVERSATION_SCOPE) || has(PINPOINT) || has_numbered_region(q) {
        return RetrievalIntent::General;
    }
    if has(DIGEST_VERB) || (has(DOC_REF) && has(COVERAGE_ASK)) {
        return RetrievalIntent::DocDigest(doc_scope[0].doc_id.clone());
    }
    RetrievalIntent::General
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scope(n: usize) -> Vec<DocScopeSummary> {
        (0..n)
            .map(|i| DocScopeSummary {
                doc_id: format!("doc-{i}"),
                title: format!("T{i}"),
                profile_line: String::new(),
            })
            .collect()
    }

    fn digest(query: &str) -> RetrievalIntent {
        classify(query, true, &scope(1))
    }

    #[test]
    fn whole_doc_asks_hit_digest() {
        for q in [
            "这篇文章讲的是什么",
            "这篇文章讲了什么",
            "帮我总结一下这篇论文",
            "这篇文档的主要内容",
            "梳理一下这个文档的结构",
            "概括本文",
            "这份报告的大意是什么",
            "what is this paper about",
            "summarize this document",
            "give me an overview of this pdf",
            "what does this report say",
            "tl;dr of this file",
        ] {
            assert!(
                matches!(digest(q), RetrievalIntent::DocDigest(ref d) if d == "doc-0"),
                "expected DocDigest for {q:?}"
            );
        }
    }

    #[test]
    fn point_fact_and_other_shapes_stay_general() {
        for q in [
            "文档里钛合金的屈服强度是多少",
            "这篇文章第三章讲了什么",
            "根据文档，疲劳极限出现在哪一页",
            "这个文件的作者是谁",
            "文档中 table 2 的数据",
            "什么是 JEV 标签",
            "你好",
            "总结一下我们刚才的讨论",
            "这两篇文章各讲了什么",
            "所有文档里都提到了什么",
        ] {
            assert_eq!(digest(q), RetrievalIntent::General, "expected General for {q:?}");
        }
    }

    #[test]
    fn requires_single_mounted_doc_and_rag() {
        assert_eq!(
            classify("这篇文章讲的是什么", true, &scope(2)),
            RetrievalIntent::General
        );
        assert_eq!(
            classify("这篇文章讲的是什么", true, &scope(0)),
            RetrievalIntent::General
        );
        assert_eq!(
            classify("这篇文章讲的是什么", false, &scope(1)),
            RetrievalIntent::General
        );
    }
}
