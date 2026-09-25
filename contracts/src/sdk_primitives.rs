//! SaC SDK 原语注册表 —— 沙箱方法单一事实源(D10, 2026-08-01)。
//!
//! 每个沙箱原语(id + capability 归属 + docstring + host handler 绑定)只在这里定义一次:
//! - `agent-loop` 的 `sdk_gate` 从本表派生 capability allowlist(替代三组硬编码常量)
//! - `code-interpreter` 从本表 codegen Python shim 方法与 docstring
//! - `rag-core` 的 host dispatch 按 `handler` 键分派实现
//!
//! 新增一个原语 = 本表一行 + handler 实现 + 提示词;不再碰多处常量。
//! 本文件只放**纯数据**;handler 实现与 fn 指针在 rag-core(见 `rag-core/src/runtime/`)。

/// 原语的 capability 归属(位标志,可组合):Base 恒开,Rag/Search 按产品 capability 挂载。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SdkCapability(u8);

impl SdkCapability {
    /// 纯 chat 也开放(沙箱基座):跨块存储 + 轻记忆 + 本地工具。
    pub const BASE: Self = Self(1);
    /// 知识库检索(rag capability)。
    pub const RAG: Self = Self(2);
    /// 联网(search capability; only web/fetch — no corpus retrieval).
    pub const SEARCH: Self = Self(4);
    /// Historical alias for RAG|SEARCH bit-union (prefer RAG / SEARCH separately).
    pub const RAG_SEARCH: Self = Self(2 | 4);

    pub fn contains(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }
}

impl std::ops::BitOr for SdkCapability {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

/// 一个沙箱原语的声明式定义。
#[derive(Debug, Clone, Copy)]
pub struct SdkPrimitive {
    /// 沙箱方法名(模型可见)。
    pub id: &'static str,
    pub capability: SdkCapability,
    /// Python shim 的方法 docstring(模型/开发者可见的教学文案)。
    pub docstring: &'static str,
    /// rag-core host dispatch 的 handler 键。
    pub handler: &'static str,
    /// Python shim 方法签名(不含 self 前缀),如 `query`。
    pub py_sig: &'static str,
    /// Python shim payload 表达式(传给 `_rpc(method, payload)`),如 `{"query": query}`。
    pub py_payload: &'static str,
    /// 返回取值路径(如 `["chunks"]`);空 = 原样返回。
    pub py_return: &'static str,
}

/// 全部 SaC SDK 原语(单一事实源)。
pub const SDK_PRIMITIVES: &[SdkPrimitive] = &[
    // ── Base(纯 chat 恒开)──────────────────────────────────────────────
    SdkPrimitive {
        id: "save",
        capability: SdkCapability::BASE,
        docstring: "Persist JSON-serializable data under a relative path (cross-block / cross-turn).",
        handler: "storage_save",
        py_sig: "self, path, data",
        py_payload: "{\"path\": path, \"data\": data}",
        py_return: "",
    },
    SdkPrimitive {
        id: "load",
        capability: SdkCapability::BASE,
        docstring: "Load data previously saved with save(path, data).",
        handler: "storage_load",
        py_sig: "self, path",
        py_payload: "{\"path\": path}",
        py_return: "[\"data\"]",
    },
    SdkPrimitive {
        id: "history",
        capability: SdkCapability::BASE,
        docstring: "Load prior conversation turns (not full chat dump into tokens).",
        handler: "memory_history",
        py_sig: "self, limit=20, query=\"\", scope=\"workspace\"",
        py_payload: "{\"limit\": limit, \"query\": query, \"scope\": scope}",
        py_return: "",
    },
    SdkPrimitive {
        id: "user_profile",
        capability: SdkCapability::BASE,
        docstring: "Load structured user profile preferences.",
        handler: "memory_user_profile",
        py_sig: "self",
        py_payload: "{}",
        py_return: "",
    },
    SdkPrimitive {
        id: "user_context",
        capability: SdkCapability::BASE,
        docstring: "Local clock / 'today' / IP-city context for time- and location-dependent facts.",
        handler: "base_user_context",
        py_sig: "self",
        py_payload: "{}",
        py_return: "",
    },
    SdkPrimitive {
        id: "calculator",
        capability: SdkCapability::BASE,
        docstring: "Evaluate a mathematical expression exactly.",
        handler: "base_calculator",
        py_sig: "self, expression",
        py_payload: "{\"expression\": expression}",
        py_return: "",
    },
    SdkPrimitive {
        id: "weather_query",
        capability: SdkCapability::BASE,
        docstring: "Weather via QWeather (now + multi-day daily forecast by default; also air/warnings/indices). \
            Pass city='北京' or lat= & lon=. Optional include='now,daily,hourly,warning,air,indices,minutely' or 'all'; \
            days=7; hours=24. Return fields: temperature/description (now), daily[{date,temp_max,temp_min,text_day,...}], \
            air, warnings, indices. Only this method name exists.",
        handler: "base_weather_query",
        py_sig: "self, city=None, location=None, lat=None, lon=None, include=None, days=None, hours=None, units=None",
        py_payload: "{\"city\": city, \"location\": location, \"lat\": lat, \"lon\": lon, \"include\": include, \"days\": days, \"hours\": hours, \"units\": units}",
        py_return: "",
    },
    // ── Rag(知识库检索)─────────────────────────────────────────────────
    SdkPrimitive {
        id: "lexical",
        capability: SdkCapability::RAG,
        docstring: "BM25/keyword retrieval. Returns a chunk list.",
        handler: "retrieval_lexical",
        py_sig: "self, query",
        py_payload: "{\"query\": query}",
        py_return: "[\"chunks\"]",
    },
    SdkPrimitive {
        id: "grep",
        capability: SdkCapability::RAG,
        docstring: "Line-level locate. pattern matches literally by default; when a literal pass \
            yields zero hits and the pattern carries regex metacharacters (| .* + ? etc.), the \
            host retries it once as a regular expression. matched_by in the payload states which \
            semantics produced the result (substring / regex / regex_fallback). Returns full \
            payload: total_hits / returned / truncated / matched_by / \
            hits[{doc_id, line, text, before, after}] / chunks[{chunk_id, doc_id, text}] (full \
            text of the chunks owning the hit lines). total_hits is exact (host-counted) and \
            matches the semantics named by matched_by.",
        handler: "retrieval_grep",
        py_sig: "self, pattern, doc_ids=None, regex=False, context=0, max_hits=50",
        py_payload: "{\"pattern\": pattern, \"regex\": regex, \"context\": context, \"max_hits\": max_hits, **({\"doc_ids\": doc_ids} if doc_ids is not None else {})}",
        py_return: "",
    },
    // ── Jev-wiki facet ops (ADR-0012 spec §3) ─────────────────────────
    SdkPrimitive {
        id: "route",
        capability: SdkCapability::RAG,
        docstring: "Facet routing: judges which facet labels a document answering this \
            query would have, then soft-matches scored chunk_facet rows. Returns \
            {query, theta, qfacets, pool_size, candidates[{rank, \
            chunk_id, doc_id, offset, len, score, head}]}. Candidates carry body \
            coordinates — feed them to read(doc_id, offset, len).",
        handler: "retrieval_route",
        py_sig: "self, query, theta=0.5, doc_ids=None, limit=50",
        py_payload: "{\"query\": query, \"theta\": theta, \"limit\": limit, **({\"doc_ids\": doc_ids} if doc_ids is not None else {})}",
        py_return: "",
    },
    SdkPrimitive {
        id: "facet",
        capability: SdkCapability::RAG,
        docstring: "Facet posting list: chunks whose compiled (axis, label) facet has \
            p >= theta, p-desc. Axes: subject/domain/form/time/space/relation; labels \
            are the closed 34-label set. Returns {facet, theta, n_chunks, \
            chunks[{chunk_id, doc_id, p, offset, len, head}]}.",
        handler: "retrieval_facet",
        py_sig: "self, axis, label, theta=0.5, doc_ids=None, limit=100",
        py_payload: "{\"axis\": axis, \"label\": label, \"theta\": theta, \"limit\": limit, **({\"doc_ids\": doc_ids} if doc_ids is not None else {})}",
        py_return: "",
    },
    SdkPrimitive {
        id: "read",
        capability: SdkCapability::RAG,
        docstring: "Canonical-body verbatim window: reads characters [offset, \
            offset+len) of a document's normalized markdown body — the same \
            coordinate system route/facet emit. len=0 reads an auto window. \
            Returns {doc_id, offset, char_len, total_chars, text, \
            source_locator, chunks[{chunk_id, offset, len, source_locator}]}.",
        handler: "retrieval_read",
        py_sig: "self, doc_id, offset, len=0",
        py_payload: "{\"doc_id\": doc_id, \"offset\": offset, \"len\": len}",
        py_return: "",
    },
    SdkPrimitive {
        id: "judge",
        capability: SdkCapability::RAG,
        docstring: "Sufficiency judgement over collected evidence: one System One \
            call per target. targets = [{\"doc_id\": id, \"offset\": n?}] or \
            [{\"text\": excerpt}]; questions = {qid: \"question\"} or {qid: \
            {\"instructions\": .., \"true\": .., \"false\": ..}}. Returns \
            {results[{target, answers|error}]}.",
        handler: "retrieval_judge",
        py_sig: "self, targets, questions, task=None",
        py_payload: "{\"targets\": targets, \"questions\": questions, **({\"task\": task} if task is not None else {})}",
        py_return: "",
    },
    // ── Evidence ledger (ADR-0012 spec §3.5) — run-scoped citation state ──
    SdkPrimitive {
        id: "ledger",
        capability: SdkCapability::RAG,
        docstring: "Evidence ledger: every route/facet/grep/read output auto-registers \
            an entry stamped eN in its result — eid/op/args/doc_ids/excerpt, plus \
            all recorded notes. Consult it before citing when unsure of provenance.",
        handler: "retrieval_ledger",
        py_sig: "self",
        py_payload: "{}",
        py_return: "",
    },
    SdkPrimitive {
        id: "note",
        capability: SdkCapability::RAG,
        docstring: "Register an entry's verbatim text as support for a constraint: \
            eid is stamped in each evidence tool's output (eN field); quote must be \
            a verbatim excerpt of that entry's content (>=20 chars, whitespace-folded \
            match — never paraphrase from memory). Returns ok nN.",
        handler: "retrieval_note",
        py_sig: "self, eid, quote, supports=\"\"",
        py_payload: "{\"eid\": eid, \"quote\": quote, \"supports\": supports}",
        py_return: "",
    },
    SdkPrimitive {
        id: "answer",
        capability: SdkCapability::RAG,
        docstring: "Delivery gate: conclusion + claims; every claim must carry \
            note_ids (registered notes) or evidence[{eid, quote}] (inline verbatim \
            check, auto-registers on pass). Passing claims are then delivered by \
            you to the user. Zero-claim conclusions are allowed for blind spots.",
        handler: "retrieval_answer",
        py_sig: "self, conclusion, claims",
        py_payload: "{\"conclusion\": conclusion, \"claims\": claims}",
        py_return: "",
    },
    // ── DAG stage document (ADR-0012 spec §4) — write node after synthesis ──
    SdkPrimitive {
        id: "stage_document",
        capability: SdkCapability::RAG,
        docstring: "Persist the synthesized analysis as an ordinary workspace \
            document (origin=dag_stage): stored as {title}.md, queued through \
            the standard ingest pipeline (chunk + lexical index + facet \
            compile), then searchable and shareable like uploads. Call once \
            per DAG round after answer(); the workspace is taken from the \
            session scope. Returns {document_id, workspace_id, origin, status}.",
        handler: "retrieval_stage_document",
        py_sig: "self, title, markdown",
        py_payload: "{\"title\": title, \"markdown\": markdown}",
        py_return: "",
    },
    // ── Search(联网)────────────────────────────────────────────────────
    SdkPrimitive {
        id: "web",
        capability: SdkCapability::SEARCH,
        docstring: "Web search (SaC). Fan-out multiple queries in one code block when needed.",
        handler: "search_web",
        py_sig: "self, query",
        py_payload: "{\"query\": query}",
        py_return: "",
    },
    SdkPrimitive {
        id: "fetch",
        capability: SdkCapability::SEARCH,
        docstring: "Fetch one URL and extract readable text.",
        handler: "search_fetch",
        py_sig: "self, url",
        py_payload: "{\"url\": url}",
        py_return: "",
    },
];

/// capability 归属查询。
pub fn primitive(id: &str) -> Option<&'static SdkPrimitive> {
    SDK_PRIMITIVES.iter().find(|p| p.id == id)
}

/// 按 capability 收集 id（原语 `capability` 位包含查询 cap）。
/// 例：`ids_for(RAG)` 含 lexical/grep；`ids_for(SEARCH)` 仅 web/fetch。
pub fn ids_for(cap: SdkCapability) -> Vec<&'static str> {
    SDK_PRIMITIVES
        .iter()
        .filter(|p| p.capability.contains(cap))
        .map(|p| p.id)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_has_unique_ids_and_handlers() {
        let mut ids = std::collections::HashSet::new();
        let mut handlers = std::collections::HashSet::new();
        for p in SDK_PRIMITIVES {
            assert!(ids.insert(p.id), "duplicate id: {}", p.id);
            assert!(handlers.insert(p.handler), "duplicate handler: {}", p.handler);
            assert!(!p.docstring.is_empty());
        }
    }

    #[test]
    fn base_always_open_and_rag_search_partitioned() {
        let base = ids_for(SdkCapability::BASE);
        let rag = ids_for(SdkCapability::RAG);
        let search = ids_for(SdkCapability::SEARCH);
        assert!(base.contains(&"save") && base.contains(&"user_context"));
        assert!(rag.contains(&"lexical") && rag.contains(&"grep"));
        assert!(search.contains(&"web") && search.contains(&"fetch"));
        // Base 原语不进入检索面;rag 检索原语不进入 search 面
        for b in &base {
            assert!(!rag.contains(b) && !search.contains(b), "{b} 不应属于检索面");
        }
        assert!(!search.contains(&"grep"));
        assert!(!rag.contains(&"web"));
    }
}
