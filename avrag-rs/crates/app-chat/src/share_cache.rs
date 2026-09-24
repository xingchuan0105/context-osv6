//! Share Q&A cache (ADR-0010 §9): exact normalized-query match only.
//!
//! - **Exact:** normalized whitespace/case query hash. Optional `CachePort` L1
//!   (process `MemoryCache` at bootstrap) plus a process-local map.
//!
//! Process-local layers are TTL-bounded. Near-zero platform cost on cache hit.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, OnceLock};
use std::time::{Duration, Instant};

use avrag_rag_core_ports::CachePort;
use contracts::chat::Citation;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Shared L1 exact-match cache (wired once at bootstrap; None = memory-only).
static SHARED_EXACT: OnceLock<Option<Arc<dyn CachePort>>> = OnceLock::new();

/// Wire the optional CachePort L1 for share Q&A exact matches. Called once
/// from bootstrap; safe to skip (in-map only, e.g. tests).
pub fn init_shared_cache(cache: Option<Arc<dyn CachePort>>) {
    let _ = SHARED_EXACT.set(cache);
}

fn shared_exact() -> Option<&'static Arc<dyn CachePort>> {
    SHARED_EXACT.get().and_then(|c| c.as_ref())
}

#[derive(Clone, Serialize, Deserialize)]
pub struct CachedShareAnswer {
    pub answer: String,
    #[serde(default)]
    pub citations: Vec<Citation>,
}

#[derive(Clone)]
struct Entry {
    payload: CachedShareAnswer,
    expires_at: Instant,
}

/// Exact match map keyed by sha256(share_token, normalized query).
static EXACT: LazyLock<Mutex<HashMap<String, Entry>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn ttl_secs() -> u64 {
    std::env::var("SHARE_QA_CACHE_TTL_SECS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(600)
}

fn enabled() -> bool {
    !matches!(
        std::env::var("SHARE_QA_CACHE_DISABLED").as_deref(),
        Ok("1") | Ok("true") | Ok("yes")
    )
}

fn normalize_query(query: &str) -> String {
    query
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn exact_key(share_token: &str, query_norm: &str) -> String {
    let mut h = Sha256::new();
    h.update(share_token.trim().as_bytes());
    h.update(b"\0");
    h.update(query_norm.as_bytes());
    format!("{:x}", h.finalize())
}

fn decode_cached(raw: &str) -> CachedShareAnswer {
    match serde_json::from_str::<CachedShareAnswer>(raw) {
        Ok(parsed) if !parsed.answer.is_empty() => parsed,
        _ => CachedShareAnswer {
            answer: raw.to_string(),
            citations: Vec::new(),
        },
    }
}

fn encode_cached(payload: &CachedShareAnswer) -> String {
    serde_json::to_string(payload).unwrap_or_else(|_| payload.answer.clone())
}

/// Lookup an exact normalized-query match for this share token.
pub async fn lookup(share_token: &str, query: &str) -> Option<CachedShareAnswer> {
    if !enabled() || share_token.trim().is_empty() || query.trim().is_empty() {
        return None;
    }
    let qn = normalize_query(query);
    let key = exact_key(share_token, &qn);
    let now = Instant::now();

    // Optional CachePort L1 (process MemoryCache at bootstrap).
    if let Some(cache) = shared_exact() {
        if let Some(raw) = cache.get(&format!("share-qa:{key}")).await {
            return Some(decode_cached(&raw));
        }
    }

    {
        let mut exact = EXACT.lock().ok()?;
        if let Some(entry) = exact.get(&key) {
            if entry.expires_at > now {
                return Some(entry.payload.clone());
            }
            exact.remove(&key);
        }
        if exact.len() > 10_000 {
            exact.retain(|_, e| e.expires_at > now);
        }
    }
    None
}

/// Store an answer under the exact normalized-query key.
pub async fn store(
    share_token: &str,
    query: &str,
    answer: &str,
    citations: &[Citation],
) {
    if !enabled() || share_token.trim().is_empty() || query.trim().is_empty() {
        return;
    }
    if answer.trim().is_empty() {
        return;
    }
    let qn = normalize_query(query);
    let key = exact_key(share_token, &qn);
    let ttl = Duration::from_secs(ttl_secs().max(30));
    let payload = CachedShareAnswer {
        answer: answer.to_string(),
        citations: citations.to_vec(),
    };
    // Optional CachePort L1 (process MemoryCache at bootstrap).
    if let Some(cache) = shared_exact() {
        let encoded = encode_cached(&payload);
        let _ = cache
            .set(&format!("share-qa:{key}"), &encoded, ttl.as_secs())
            .await;
    }
    let entry = Entry {
        payload,
        expires_at: Instant::now() + ttl,
    };
    if let Ok(mut exact) = EXACT.lock() {
        exact.insert(key, entry);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn exact_roundtrip() {
        store("tok-a", "What is X?", "answer-x", &[]).await;
        let hit = lookup("tok-a", "What is X?").await;
        assert_eq!(hit.as_ref().map(|h| h.answer.as_str()), Some("answer-x"));
        assert_eq!(
            lookup("tok-a", "what  is   x?")
                .await
                .as_ref()
                .map(|h| h.answer.as_str()),
            Some("answer-x")
        );
        assert!(lookup("tok-b", "What is X?").await.is_none());
    }

    #[tokio::test]
    async fn exact_roundtrip_keeps_citations() {
        let citations = vec![Citation {
            source_scope: None,
            citation_status: None,
            citation_id: 1,
            doc_id: "doc-1".to_string(),
            chunk_id: Some("chunk-1".to_string()),
            page: None,
            doc_name: "Doc One".to_string(),
            preview: None,
            content: Some("chunk body".to_string()),
            score: 0.9,
            layer: None,
            chunk_type: None,
            asset_id: None,
            caption: None,
            image_url: None,
            parser_backend: None,
            source_locator: None,
            parse_run_id: None,
        }];
        store("tok-cite", "What is X?", "answer [[cite:chunk-1]]", &citations).await;
        let hit = lookup("tok-cite", "What is X?").await.expect("cached");
        assert_eq!(hit.answer, "answer [[cite:chunk-1]]");
        assert_eq!(hit.citations.len(), 1);
        assert_eq!(hit.citations[0].chunk_id.as_deref(), Some("chunk-1"));
        assert_eq!(hit.citations[0].content.as_deref(), Some("chunk body"));
    }
}
