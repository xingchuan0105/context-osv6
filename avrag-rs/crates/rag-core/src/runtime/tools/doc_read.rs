//! `doc_read` op (ADR-0012 §3.3): canonical-body character window.
//!
//! The canonical body is the document's normalized markdown — chunk texts
//! joined by "\n\n". `route`/`facet` emit `(doc_id, offset, len)` coordinates
//! into it; this op reconstructs the covering span and returns the slice.
//! `len=0` requests an automatic window of up to `AUTO_READ_LIMIT` chars.

use avrag_retrieval_data_plane::BodyWindow;
use contracts::auth_runtime::AuthContext;
use contracts::{DocReadArgs, ToolResult, ToolStatus, ToolTrace};
use uuid::Uuid;

use crate::RagRuntime;

/// Automatic read window (jevwiki READ_AUTO_LIMIT).
const AUTO_READ_LIMIT: i64 = 16_000;
/// Hard cap for explicit `len` — a single tool result must stay context-sized.
const MAX_READ_LIMIT: i64 = 64_000;

pub async fn run(runtime: &RagRuntime, auth: &AuthContext, args: &serde_json::Value) -> ToolResult {
    let args: DocReadArgs = match serde_json::from_value(args.clone()) {
        Ok(a) => a,
        Err(e) => return super::error_result("doc_read", format!("invalid args: {e}")),
    };
    let doc_id = match Uuid::parse_str(args.doc_id.trim()) {
        Ok(id) => id,
        Err(e) => return super::error_result("doc_read", format!("invalid doc_id: {e}")),
    };
    let offset = args.offset.min(i64::MAX as u64) as i64;

    let started = std::time::Instant::now();
    let len = if args.len == 0 {
        // Probe for the body length, then read the auto window.
        match runtime.data_plane.body_window(auth, doc_id, offset, 0).await {
            Ok(w) => (w.total_chars - offset).clamp(0, AUTO_READ_LIMIT),
            Err(e) => return super::error_result("doc_read", e.to_string()),
        }
    } else {
        (args.len.min(i64::MAX as u64) as i64).clamp(0, MAX_READ_LIMIT)
    };
    if len == 0 {
        return ok(doc_id, offset, String::new(), 0, &[], started);
    }

    match runtime
        .data_plane
        .body_window(auth, doc_id, offset, len)
        .await
    {
        Ok(window) => {
            let text = slice_body(&window, offset, len);
            ok(
                doc_id,
                offset,
                text,
                window.total_chars,
                &window.chunks,
                started,
            )
        }
        Err(e) => super::error_result("doc_read", e.to_string()),
    }
}

/// Reconstruct the canonical body over the covering chunks and slice
/// `[offset, offset+len)`. Gap positions between chunks are the "\n\n"
/// separators — filled with '\n' so coordinates stay exact.
pub(crate) fn slice_body(window: &BodyWindow, offset: i64, len: i64) -> String {
    let Some(first) = window.chunks.first() else {
        return String::new();
    };
    let mut buf = String::new();
    let mut cursor = first.body_offset;
    for chunk in &window.chunks {
        while cursor < chunk.body_offset {
            buf.push('\n');
            cursor += 1;
        }
        buf.push_str(&chunk.text);
        cursor = chunk.body_offset + chunk.body_len;
    }
    let skip = (offset - first.body_offset).max(0) as usize;
    buf.chars().skip(skip).take(len.max(0) as usize).collect()
}

fn ok(
    doc_id: Uuid,
    offset: i64,
    text: String,
    total_chars: i64,
    chunks: &[avrag_retrieval_data_plane::BodyWindowChunk],
    started: std::time::Instant,
) -> ToolResult {
    // §3.3 出处: `source_locator` anchors the chunk covering `offset`;
    // `chunks` carries per-chunk locators when the window spans pages.
    let covering = chunks
        .iter()
        .find(|c| c.body_offset <= offset && offset < c.body_offset + c.body_len)
        .or_else(|| chunks.first());
    let chunk_rows: Vec<serde_json::Value> = chunks
        .iter()
        .map(|c| {
            serde_json::json!({
                "chunk_id": c.chunk_id.to_string(),
                "offset": c.body_offset,
                "len": c.body_len,
                "source_locator": c.source_locator,
            })
        })
        .collect();
    ToolResult {
        tool: "doc_read".to_string(),
        version: "1.0".to_string(),
        status: ToolStatus::Ok,
        data: Some(serde_json::json!({
            "doc_id": doc_id.to_string(),
            "offset": offset,
            "char_len": text.chars().count(),
            "total_chars": total_chars,
            "text": text,
            "source_locator": covering.and_then(|c| c.source_locator.clone()),
            "chunks": chunk_rows,
        })),
        trace: Some(ToolTrace {
            elapsed_ms: Some(started.elapsed().as_millis() as u64),
            raw_hit_count: None,
            hydrated_hit_count: None,
            degrade_reason: None,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use avrag_retrieval_data_plane::BodyWindowChunk;

    fn chunk(id: u128, offset: i64, text: &str) -> BodyWindowChunk {
        BodyWindowChunk {
            chunk_id: Uuid::from_u128(id),
            body_offset: offset,
            body_len: text.chars().count() as i64,
            text: text.to_string(),
            source_locator: None,
        }
    }

    #[test]
    fn slice_body_reassembles_separators_and_offsets() {
        // Canonical body: "AAA\n\nBBB\n\nCCC"; chunks at 0/5/10, len 3.
        let w = BodyWindow {
            total_chars: 13,
            chunks: vec![
                chunk(1, 0, "AAA"),
                chunk(2, 5, "BBB"),
                chunk(3, 10, "CCC"),
            ],
        };
        assert_eq!(slice_body(&w, 0, 13), "AAA\n\nBBB\n\nCCC");
        // Mid-chunk window spanning a separator boundary.
        assert_eq!(slice_body(&w, 2, 6), "A\n\nBBB");
        // Window inside one chunk.
        assert_eq!(slice_body(&w, 6, 2), "BB");
    }

    #[test]
    fn slice_body_empty_window() {
        assert_eq!(
            slice_body(&BodyWindow::default(), 0, 10),
            "",
            "no covering chunks → empty"
        );
    }
}
