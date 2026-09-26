//! Chinese-aware tokenization for PostgreSQL full-text search (`simple` config + space-separated tokens).

use std::sync::OnceLock;

use jieba_rs::Jieba;

static JIEBA: OnceLock<Jieba> = OnceLock::new();

fn jieba() -> &'static Jieba {
    JIEBA.get_or_init(Jieba::new)
}

/// Segment text for FTS indexing / querying (jieba for CJK, whitespace for Latin).
pub fn segment_for_fts(text: &str) -> String {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    jieba().cut(trimmed, false).join(" ")
}

/// Build stored search tokens from user content and optional resolved query.
pub fn merge_search_tokens(content: &str, resolved_query: Option<&str>) -> String {
    let mut tokens = segment_for_fts(content);
    if let Some(resolved) = resolved_query.map(str::trim).filter(|s| !s.is_empty()) {
        let resolved_tokens = segment_for_fts(resolved);
        if !resolved_tokens.is_empty() {
            if tokens.is_empty() {
                tokens = resolved_tokens;
            } else {
                tokens.push(' ');
                tokens.push_str(&resolved_tokens);
            }
        }
    }
    tokens.trim().to_string()
}

/// Single-char function words that are never meaningful LIKE anchors on their
/// own (CJK particles/prepositions/copulas). Stripped from term edges and
/// dropped as standalone jieba tokens.
const TERM_PARTICLES: &[char] = &[
    '的', '了', '呢', '吗', '吧', '呀', '啊', '是', '和', '与', '或', '并', '及', '对', '为', '以',
    '按', '从', '到', '被', '把', '向', '之', '其', '这', '那', '等', '些', '很', '也', '都', '就',
    '还', '才', '只', '在', '内', '上', '下', '前', '后', '里', '外', '中',
];

fn is_cjk(c: char) -> bool {
    ('\u{4E00}'..='\u{9FFF}').contains(&c)
}

fn is_term_noise(c: char) -> bool {
    // Keep letters/digits/CJK; punctuation (CJK or ASCII) and symbols are
    // never part of a LIKE anchor.
    !(c.is_alphanumeric() || is_cjk(c))
}

fn strip_term_edges(t: &str) -> &str {
    let mut s = t.trim();
    loop {
        let trimmed = s
            .trim_matches(is_term_noise)
            .trim_start_matches(|c| TERM_PARTICLES.contains(&c))
            .trim_end_matches(|c| TERM_PARTICLES.contains(&c));
        if trimmed.len() == s.len() {
            return s;
        }
        s = trimmed;
    }
}

/// Shape a lexical query into LIKE-anchor terms (2026-09-26, E2E-149 q133/q134
/// class): whitespace-split pieces ≥6 chars containing CJK are jieba-segmented
/// into dictionary words — whole clauses as single patterns are a guaranteed
/// 0-hit. Short pieces and ASCII pieces (ids, code identifiers) stay whole;
/// particle edges are stripped everywhere; duplicates drop, order preserved.
///
/// Single source of truth shared by the sandbox bridge (`client.lexical`) and
/// the pgvector data plane (`split_terms`).
pub fn split_lexical_terms(query: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut push = |t: String| {
        if !t.is_empty() && !out.iter().any(|e| e == &t) {
            out.push(t);
        }
    };
    for piece in query.split_whitespace() {
        let piece = strip_term_edges(piece);
        if piece.is_empty() {
            continue;
        }
        if piece.chars().any(is_cjk) && piece.chars().count() >= 6 {
            for word in jieba().cut(piece, false) {
                let word = strip_term_edges(word);
                if word.is_empty() {
                    continue;
                }
                let chars: Vec<char> = word.chars().collect();
                if chars.len() == 1 && TERM_PARTICLES.contains(&chars[0]) {
                    continue;
                }
                push(word.to_string());
            }
        } else {
            push(piece.to_string());
        }
    }
    out
}

/// Merge ranked hit lists with reciprocal rank fusion (RRF).
pub fn rrf_merge<T, F>(lists: &[&[T]], key: F, limit: usize) -> Vec<T>
where
    T: Clone,
    F: Fn(&T) -> i64,
{
    const K: f64 = 60.0;
    let mut scores: std::collections::HashMap<i64, f64> = std::collections::HashMap::new();
    let mut items: std::collections::HashMap<i64, T> = std::collections::HashMap::new();

    for list in lists {
        for (rank, item) in list.iter().enumerate() {
            let id = key(item);
            scores.insert(
                id,
                scores.get(&id).copied().unwrap_or(0.0) + 1.0 / (K + rank as f64 + 1.0),
            );
            items.entry(id).or_insert_with(|| item.clone());
        }
    }

    let mut ranked: Vec<(i64, f64)> = scores.into_iter().collect();
    ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

    ranked
        .into_iter()
        .take(limit)
        .map(|(id, _)| items.remove(&id).expect("score id must exist in items"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segment_for_fts_splits_chinese() {
        let segmented = segment_for_fts("反脆弱性是什么");
        assert!(segmented.contains(' '));
        assert!(segmented.split_whitespace().count() >= 2);
    }

    #[test]
    fn merge_search_tokens_combines_content_and_resolved() {
        let tokens = merge_search_tokens("Who wrote it?", Some("Who wrote Antifragile?"));
        assert!(!tokens.is_empty());
    }

    #[test]
    fn rrf_merge_prefers_items_in_multiple_lists() {
        #[derive(Clone)]
        struct Hit {
            id: i64,
        }
        let a = [Hit { id: 1 }, Hit { id: 2 }];
        let b = [Hit { id: 2 }, Hit { id: 3 }];
        let merged = rrf_merge(&[&a, &b], |h| h.id, 2);
        assert_eq!(merged.len(), 2);
        assert_eq!(merged[0].id, 2);
    }

    #[test]
    fn long_cjk_clauses_are_jieba_segmented() {
        // E2E-149 q133 shape: one whole-clause "term" was a guaranteed 0-hit.
        let terms = split_lexical_terms(
            "检索Y冷冻设备公司2020年营业收入 并核对2019年营业收入或2020年较2019年减少金额",
        );
        assert!(terms.contains(&"营业".to_string()) || terms.contains(&"营业收入".to_string()), "{terms:?}");
        assert!(terms.contains(&"冷冻".to_string()) || terms.contains(&"冷冻设备".to_string()), "{terms:?}");
        assert!(terms.contains(&"2020".to_string()), "{terms:?}");
        assert!(terms.contains(&"金额".to_string()) || terms.contains(&"减少".to_string()), "{terms:?}");
        // No piece survives as a whole clause.
        assert!(
            !terms.iter().any(|t| t.chars().count() > 8),
            "whole clause leaked through: {terms:?}"
        );
    }

    #[test]
    fn particle_edges_are_stripped() {
        // q046: 的决策日期 must anchor on 决策日期, not the leading 的.
        assert_eq!(split_lexical_terms("的决策日期"), vec!["决策日期".to_string()]);
        assert_eq!(split_lexical_terms("ADR 0004 的决策日期"), vec!["ADR".to_string(), "0004".to_string(), "决策日期".to_string()]);
    }

    #[test]
    fn short_cjk_and_ascii_pieces_stay_whole() {
        // Existing good path (q043 style) must be untouched.
        assert_eq!(
            split_lexical_terms("Y冷冻设备 收入 增长"),
            vec!["Y冷冻设备".to_string(), "收入".to_string(), "增长".to_string()]
        );
        // ASCII identifiers / ids are never segmented.
        assert_eq!(
            split_lexical_terms("code_gen_query.rs ADR-0009"),
            vec!["code_gen_query.rs".to_string(), "ADR-0009".to_string()]
        );
    }

    #[test]
    fn duplicates_drop_and_empty_input_is_empty() {
        assert_eq!(
            split_lexical_terms("决策日期 决策日期 决策日期"),
            vec!["决策日期".to_string()]
        );
        assert!(split_lexical_terms("   ").is_empty());
        assert!(split_lexical_terms("的了是").is_empty());
    }
}
