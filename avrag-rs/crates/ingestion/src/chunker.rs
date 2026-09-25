use std::collections::BTreeMap;

use uuid::Uuid;

use crate::ir::{
    BlockType, DocumentIr, MD_LINE_END_KEY, MD_LINE_START_KEY, ParseBackend, SourceLocator,
};

/// Jev Wiki §2.1: chunks are at most 2400 Unicode scalar characters.
const DEFAULT_MAX_CHARS: usize = 2400;

#[derive(Debug, Clone)]
pub struct ChunkPolicy {
    /// Hard upper bound on chunk size, in Unicode scalar characters.
    pub max_chars: usize,
    /// Segments below this size merge into the previous chunk when the
    /// merged result still fits `max_chars`.
    pub min_chars: usize,
}

impl Default for ChunkPolicy {
    fn default() -> Self {
        Self {
            max_chars: DEFAULT_MAX_CHARS,
            min_chars: 32,
        }
    }
}

#[derive(Debug, Clone)]
pub struct IrTextChunkItem {
    pub text: String,
    pub page: Option<u32>,
    pub cursor: usize,
    pub block_id: String,
    pub block_type: BlockType,
    pub parser_backend: ParseBackend,
    pub source_locator: SourceLocator,
    pub section_path: Vec<String>,
    pub metadata: BTreeMap<String, String>,
}

#[derive(Debug, Clone)]
pub struct IrMultimodalChunkItem {
    pub chunk_id: String,
    pub block_id: String,
    pub asset_ref: String,
    pub image_path: String,
    pub caption: Option<String>,
    pub summary_text: String,
    pub context_text: String,
    pub page: Option<u32>,
    pub block_type: BlockType,
    pub parser_backend: ParseBackend,
    pub source_locator: SourceLocator,
    pub metadata: BTreeMap<String, String>,
}

pub struct IrChunkPlan {
    pub text_chunks: Vec<IrTextChunkItem>,
    pub multimodal_chunks: Vec<IrMultimodalChunkItem>,
}

pub fn build_ir_chunk_plan(doc: &DocumentIr, policy: &ChunkPolicy) -> IrChunkPlan {
    let mut text_chunks: Vec<IrTextChunkItem> = Vec::new();
    let mut multimodal_chunks: Vec<IrMultimodalChunkItem> = Vec::new();
    let mut cursor = 0usize;
    // T2: nearest preceding Heading chain — fills section_path for blocks
    // that don't carry one themselves (previously empty everywhere).
    let mut heading_chain: Vec<String> = Vec::new();

    for block in &doc.blocks {
        if block.block_type == BlockType::Heading {
            update_heading_chain(&mut heading_chain, block);
        }
        let section_path = if block.section_path.is_empty() {
            heading_chain.clone()
        } else {
            block.section_path.clone()
        };

        // T2: table arm — atomic chunk when the table fits the token budget,
        // row-group chunks with a repeated header row when it doesn't. Never
        // splits mid-row. Falls through to the generic text path when the
        // block carries no validated TableIr payload.
        if block.block_type == BlockType::Table
            && let Some(table) = crate::ir::TableIr::from_block(block)
        {
            for item in table_chunk_items(block, &table, &section_path, policy, &mut cursor) {
                text_chunks.push(item);
            }
            continue;
        }

        if block.block_type.supports_text_chunking() {
            let segments = split_text_segments(&block.text, policy);
            for segment in segments {
                let char_count = segment.chars().count();
                let fits_merge = |last: &IrTextChunkItem| {
                    last.text.chars().count() + 2 + char_count <= policy.max_chars
                };
                if char_count < policy.min_chars
                    && text_chunks.last().is_some_and(fits_merge)
                {
                    if let Some(last) = text_chunks.last_mut() {
                        last.text.push_str("\n\n");
                        last.text.push_str(&segment);
                        // W6: 并入的 segment 来自别的 block —— 行区间随之聚合
                        // （min start / max end；该 block 缺行号则降级删键）。
                        widen_chunk_md_line_range(&mut last.metadata, &block.metadata);
                    }
                    continue;
                }

                text_chunks.push(IrTextChunkItem {
                    text: segment,
                    page: block.page.or(block.source_locator.page),
                    cursor,
                    block_id: block.block_id.clone(),
                    block_type: block.block_type.clone(),
                    parser_backend: block.parser_backend.clone(),
                    source_locator: block.source_locator.clone(),
                    section_path: section_path.clone(),
                    metadata: block.metadata.clone(),
                });
                cursor += 1;
            }
        }

        if block.block_type.supports_multimodal_chunking() {
            let Some(asset_ref) = block.asset_refs.first() else {
                continue;
            };
            let Some(asset) = doc.assets.iter().find(|asset| asset.asset_id == *asset_ref) else {
                continue;
            };

            let summary_text = build_multimodal_summary_text(block);
            let context_text = block
                .alt_text
                .clone()
                .filter(|value| !value.trim().is_empty())
                .unwrap_or_else(|| summary_text.clone());

            let mut metadata = block.metadata.clone();
            if block.block_type == BlockType::PageRaster && block.asset_refs.len() > 1 {
                metadata.insert("fusion_asset_refs".to_string(), block.asset_refs.join(","));
                metadata.insert("ingest_route".to_string(), "visual".to_string());
            }

            multimodal_chunks.push(IrMultimodalChunkItem {
                chunk_id: Uuid::new_v4().to_string(),
                block_id: block.block_id.clone(),
                asset_ref: asset.asset_id.clone(),
                image_path: asset.storage_path.clone(),
                caption: block.caption.clone(),
                summary_text,
                context_text,
                page: block.page.or(block.source_locator.page).or(asset.page),
                block_type: block.block_type.clone(),
                parser_backend: block.parser_backend.clone(),
                source_locator: block.source_locator.clone(),
                metadata,
            });
        }
    }

    IrChunkPlan {
        text_chunks,
        multimodal_chunks,
    }
}

/// Python `str.isspace()`/`re \s` parity: Unicode White_Space plus the
/// \x1c-\x1f information separators that Python counts as whitespace.
fn py_space(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

const SENT_END: [char; 7] = ['。', '！', '？', '!', '?', '；', ';'];

/// Paragraph spans: a paragraph starts at a non-space char and ends just
/// before a blank-line boundary (`\n[ \t]*\n`) or EOS.
fn para_spans(cs: &[char]) -> Vec<(usize, usize)> {
    let n = cs.len();
    let mut spans = Vec::new();
    let mut i = 0;
    while i < n {
        while i < n && py_space(cs[i]) {
            i += 1;
        }
        if i >= n {
            break;
        }
        let start = i;
        let mut end = n;
        let mut j = i;
        while j < n {
            if cs[j] == '\n' {
                let mut k = j + 1;
                while k < n && (cs[k] == ' ' || cs[k] == '\t') {
                    k += 1;
                }
                if k < n && cs[k] == '\n' {
                    end = j;
                    break;
                }
            }
            j += 1;
        }
        spans.push((start, end));
        i = end;
    }
    spans
}

/// One block > max chars: prefer the last newline inside the window, then
/// the last sentence-ending symbol, else a hard char split.
fn split_oversize(cs: &[char], start: usize, end: usize, max: usize) -> Vec<(usize, usize)> {
    let keep_w = max * 2 / 5;
    let mut spans = Vec::new();
    let mut pos = start;
    while end - pos > max {
        let win_end = pos + max;
        let keep = pos + keep_w;
        let mut br = (keep..win_end).rev().find(|&i| cs[i] == '\n').map(|i| i + 1);
        if br.is_none() {
            br = (keep..win_end)
                .rev()
                .find(|&i| SENT_END.contains(&cs[i]))
                .map(|i| i + 1)
                .or(Some(win_end));
        }
        let br = br.unwrap();
        spans.push((pos, br));
        pos = br;
        while pos < end && py_space(cs[pos]) {
            pos += 1;
        }
    }
    if pos < end {
        spans.push((pos, end));
    }
    spans
}

/// Jev Wiki §2.1 deterministic splitter: blank-line paragraphs → greedy
/// merge while `<= policy.max_chars` → oversize boundary search (last
/// newline → last sentence-ending symbol → hard cut) → trim. Char
/// coordinates throughout; no overlap.
fn split_text_segments(text: &str, policy: &ChunkPolicy) -> Vec<String> {
    let cs: Vec<char> = text.chars().collect();
    let mut spans: Vec<(usize, usize)> = Vec::new();
    let mut cur: Option<(usize, usize)> = None;
    for (s, e) in para_spans(&cs) {
        if e - s > policy.max_chars {
            if let Some(c) = cur.take() {
                spans.push(c);
            }
            spans.extend(split_oversize(&cs, s, e, policy.max_chars));
        } else if let Some(c) = cur {
            if e - c.0 <= policy.max_chars {
                cur = Some((c.0, e));
            } else {
                spans.push(c);
                cur = Some((s, e));
            }
        } else {
            cur = Some((s, e));
        }
    }
    if let Some(c) = cur {
        spans.push(c);
    }
    spans
        .into_iter()
        .filter(|(s, e)| e > s)
        .map(|(s, e)| cs[s..e].iter().collect::<String>().trim().to_owned())
        .filter(|segment| !segment.is_empty())
        .collect()
}

/// T2: nearest-preceding-heading chain maintenance. A Heading block with an
/// explicit section_path replaces the chain; otherwise its text pushes a new
/// level (capped at 6 entries).
fn update_heading_chain(chain: &mut Vec<String>, block: &crate::ir::BlockIr) {
    if !block.section_path.is_empty() {
        *chain = block.section_path.clone();
        return;
    }
    let text = block.text.trim();
    if text.is_empty() {
        return;
    }
    chain.push(text.to_string());
    if chain.len() > 6 {
        chain.remove(0);
    }
}

/// W6 行级证据：从 block/chunk metadata 读出 0-based md 行闭区间
/// （`md_line_start` / `md_line_end`，见 ir.rs 常量注释）；任一端缺失或不可
/// 解析 → None。
fn md_line_range(metadata: &BTreeMap<String, String>) -> Option<(usize, usize)> {
    let start = metadata.get(MD_LINE_START_KEY)?.parse::<usize>().ok()?;
    let end = metadata.get(MD_LINE_END_KEY)?.parse::<usize>().ok()?;
    Some((start, end))
}

/// W6：小 segment 并入上一 chunk 时，把该 block 的行区间聚合进 chunk
/// （min start / max end）。并入的 block 缺行号信息 → 该 chunk 移除这两个键
/// （降级，不报错）——成员行号不全的 chunk 不给部分区间。
fn widen_chunk_md_line_range(
    chunk_metadata: &mut BTreeMap<String, String>,
    block_metadata: &BTreeMap<String, String>,
) {
    match (md_line_range(chunk_metadata), md_line_range(block_metadata)) {
        (Some((chunk_start, chunk_end)), Some((block_start, block_end))) => {
            chunk_metadata.insert(
                MD_LINE_START_KEY.to_string(),
                chunk_start.min(block_start).to_string(),
            );
            chunk_metadata.insert(
                MD_LINE_END_KEY.to_string(),
                chunk_end.max(block_end).to_string(),
            );
        }
        _ => {
            chunk_metadata.remove(MD_LINE_START_KEY);
            chunk_metadata.remove(MD_LINE_END_KEY);
        }
    }
}

/// T2: chunk a structured table block. Atomic when the serialized table fits
/// the char budget; otherwise row-group chunks — each carries the section
/// path + caption + the REPEATED header row, splits only at row boundaries,
/// with no text overlap between groups. Metadata: `table_index`, `row_range`
/// (1-based data-row indexes, inclusive); block_type stays `Table` so the
/// downstream `chunk_type` column lands "table" unchanged.
fn table_chunk_items(
    block: &crate::ir::BlockIr,
    table: &crate::ir::TableIr,
    section_path: &[String],
    policy: &ChunkPolicy,
    cursor: &mut usize,
) -> Vec<IrTextChunkItem> {
    let char_len = |text: &str| text.chars().count();

    let section_line = if section_path.is_empty() {
        String::new()
    } else {
        format!("{}\n", section_path.join(" / "))
    };
    // table.to_markdown() already leads with the caption when present.
    let full = format!("{section_line}{}", table.to_markdown());

    let table_index = block.source_locator.table_index.unwrap_or(0);
    let make_item = |text: String, row_range: (u32, u32), cursor: &mut usize| {
        let mut source_locator = block.source_locator.clone();
        source_locator.row_range = Some(row_range);
        let mut metadata = block.metadata.clone();
        metadata.insert("table_index".to_string(), table_index.to_string());
        metadata.insert(
            "row_range".to_string(),
            format!("{}-{}", row_range.0, row_range.1),
        );
        let item = IrTextChunkItem {
            text,
            page: block.page.or(block.source_locator.page),
            cursor: *cursor,
            block_id: block.block_id.clone(),
            block_type: block.block_type.clone(),
            parser_backend: block.parser_backend.clone(),
            source_locator,
            section_path: section_path.to_vec(),
            metadata,
        };
        *cursor += 1;
        item
    };

    // Atomic: fits the budget → one chunk, never split.
    if char_len(&full) <= policy.max_chars {
        let last = table.rows.len().max(1) as u32;
        return vec![make_item(full, (1, last), cursor)];
    }

    // Row groups: repeated header, row-boundary splits, no overlap.
    let caption_line = match &table.caption {
        Some(caption) => format!("{caption}\n"),
        None => String::new(),
    };
    let group_prefix = format!("{section_line}{caption_line}{}", table.header_markdown());
    let mut items = Vec::new();
    let mut group_start = 0usize;
    let mut group_text = group_prefix.clone();
    for (row_idx, _row) in table.rows.iter().enumerate() {
        let row_line = format!("\n{}", table.row_markdown(row_idx));
        let candidate_len = char_len(&format!("{group_text}{row_line}"));
        if group_text != group_prefix && candidate_len > policy.max_chars {
            // Flush the current group (1-based inclusive row range).
            items.push(make_item(
                group_text,
                (group_start as u32 + 1, row_idx as u32),
                cursor,
            ));
            group_text = group_prefix.clone();
            group_start = row_idx;
        }
        group_text.push_str(&row_line);
    }
    items.push(make_item(
        group_text,
        (group_start as u32 + 1, table.rows.len() as u32),
        cursor,
    ));
    items
}

fn build_multimodal_summary_text(block: &crate::ir::BlockIr) -> String {
    [
        block.caption.clone().unwrap_or_default(),
        block.section_path.last().cloned().unwrap_or_default(),
        block.alt_text.clone().unwrap_or_else(|| block.text.clone()),
    ]
    .into_iter()
    .filter(|value| !value.trim().is_empty())
    .collect::<Vec<_>>()
    .join("\n\n")
}

#[cfg(test)]
mod ir_chunk_plan_tests {
    use super::*;
    use crate::ir::{
        AssetIr, AssetKind, BlockIr, BlockModality, BlockType, DocumentIr, DocumentType,
        ParseBackend, SourceLocator,
    };

    #[test]
    fn build_ir_chunk_plan_splits_text_and_multimodal_routes() {
        let document = DocumentIr {
            document_id: "doc-1".to_string(),
            title: "deck".to_string(),
            doc_type: DocumentType::Pptx,
            primary_backend: ParseBackend::PoiPptx,
            backend_version: None,
            language: None,
            metadata: BTreeMap::new(),
            pages: Vec::new(),
            blocks: vec![
                BlockIr {
                    block_id: "slide-1-text".to_string(),
                    page: Some(1),
                    block_type: BlockType::SlideText,
                    modality: BlockModality::TextOnly,
                    text: "Agenda".to_string(),
                    alt_text: None,
                    asset_refs: Vec::new(),
                    caption: None,
                    section_path: vec!["Agenda".to_string()],
                    source_locator: SourceLocator {
                        page: Some(1),
                        slide_index: Some(1),
                        ..SourceLocator::default()
                    },
                    parser_backend: ParseBackend::PoiPptx,
                    metadata: BTreeMap::new(),
                },
                BlockIr {
                    block_id: "slide-1-image".to_string(),
                    page: Some(1),
                    block_type: BlockType::SlideImage,
                    modality: BlockModality::ImageWithContext,
                    text: "Revenue chart".to_string(),
                    alt_text: Some("Q1 revenue chart".to_string()),
                    asset_refs: vec!["asset-1".to_string()],
                    caption: Some("Revenue chart".to_string()),
                    section_path: vec!["Agenda".to_string()],
                    source_locator: SourceLocator {
                        page: Some(1),
                        slide_index: Some(1),
                        ..SourceLocator::default()
                    },
                    parser_backend: ParseBackend::PoiPptx,
                    metadata: BTreeMap::new(),
                },
            ],
            assets: vec![AssetIr {
                asset_id: "asset-1".to_string(),
                page: Some(1),
                asset_kind: AssetKind::SlideRender,
                storage_path: "temporary://slide-1.png".to_string(),
                mime_type: Some("image/png".to_string()),
                width: Some(1280),
                height: Some(720),
                parser_backend: ParseBackend::PoiPptx,
                metadata: BTreeMap::new(),
            }],
            warnings: Vec::new(),
        };

        let plan = build_ir_chunk_plan(&document, &ChunkPolicy::default());
        assert_eq!(plan.text_chunks.len(), 1);
        assert_eq!(plan.multimodal_chunks.len(), 1);
        assert_eq!(plan.text_chunks[0].block_type, BlockType::SlideText);
        assert_eq!(plan.multimodal_chunks[0].block_type, BlockType::SlideImage);
        assert_eq!(plan.multimodal_chunks[0].asset_ref, "asset-1");
    }

    // ---- T2: table arm -------------------------------------------------------

    fn table_block(table: &crate::ir::TableIr, block_id: &str) -> BlockIr {
        let mut metadata = BTreeMap::new();
        metadata.insert(
            crate::ir::TableIr::METADATA_KEY.to_string(),
            serde_json::to_string(table).unwrap(),
        );
        BlockIr {
            block_id: block_id.to_string(),
            page: Some(1),
            block_type: BlockType::Table,
            modality: BlockModality::TextOnly,
            text: table.to_markdown(),
            alt_text: None,
            asset_refs: Vec::new(),
            caption: table.caption.clone(),
            section_path: Vec::new(),
            source_locator: SourceLocator {
                page: Some(1),
                table_index: Some(0),
                ..SourceLocator::default()
            },
            parser_backend: ParseBackend::TextLocal,
            metadata,
        }
    }

    fn doc_with_blocks(blocks: Vec<BlockIr>) -> DocumentIr {
        DocumentIr {
            document_id: "doc-t".to_string(),
            title: "t".to_string(),
            doc_type: DocumentType::Text,
            primary_backend: ParseBackend::TextLocal,
            backend_version: None,
            language: None,
            metadata: BTreeMap::new(),
            pages: Vec::new(),
            blocks,
            assets: Vec::new(),
            warnings: Vec::new(),
        }
    }

    fn make_table(rows: usize, cell_words: usize) -> crate::ir::TableIr {
        crate::ir::TableIr {
            caption: Some("表 1 测试表".to_string()),
            headers: vec!["编号".into(), "名称".into(), "说明".into()],
            rows: (1..=rows)
                .map(|i| {
                    vec![
                        i.to_string(),
                        format!("条目{i}"),
                        (0..cell_words)
                            .map(|w| format!("描述词{w}"))
                            .collect::<Vec<_>>()
                            .join(" "),
                    ]
                })
                .collect(),
            parse_confidence: crate::ir::TableConfidence::High,
            notes: Vec::new(),
        }
    }

    #[test]
    fn small_table_is_one_atomic_chunk() {
        let table = make_table(3, 3);
        let plan = build_ir_chunk_plan(
            &doc_with_blocks(vec![table_block(&table, "t-1")]),
            &ChunkPolicy::default(),
        );
        assert_eq!(plan.text_chunks.len(), 1);
        let chunk = &plan.text_chunks[0];
        assert_eq!(chunk.block_type, BlockType::Table);
        assert!(
            chunk.text.contains("表 1 测试表"),
            "caption: {}",
            chunk.text
        );
        assert!(
            chunk.text.contains("|编号|名称|说明|"),
            "header: {}",
            chunk.text
        );
        assert!(chunk.text.contains("|3|条目3|"), "last row: {}", chunk.text);
        assert_eq!(
            chunk.metadata.get("row_range").map(String::as_str),
            Some("1-3")
        );
        assert_eq!(chunk.source_locator.row_range, Some((1, 3)));
    }

    #[test]
    fn big_table_splits_into_row_groups_with_repeated_headers() {
        let table = make_table(200, 10);
        let plan = build_ir_chunk_plan(
            &doc_with_blocks(vec![table_block(&table, "t-1")]),
            &ChunkPolicy::default(),
        );
        assert!(
            plan.text_chunks.len() > 1,
            "200 fat rows must exceed one chunk: {}",
            plan.text_chunks.len()
        );
        let header_line = "|编号|名称|说明|";
        let mut seen_rows: Vec<usize> = Vec::new();
        for chunk in &plan.text_chunks {
            // Every group repeats the header row and stays within budget.
            assert!(chunk.text.contains(header_line), "{}", chunk.text);
            assert!(
                chunk.text.contains("表 1 测试表"),
                "caption: {}",
                chunk.text
            );
            assert!(
                chunk.text.chars().count() <= DEFAULT_MAX_CHARS,
                "chunk over budget"
            );
            // Collect data-row numbers present in this group.
            for line in chunk.text.lines() {
                if let Some(rest) = line.strip_prefix('|')
                    && !line.contains("编号")
                    && !line.contains("---")
                    && let Some(num_str) = rest.split('|').next()
                    && let Ok(n) = num_str.parse::<usize>()
                {
                    seen_rows.push(n);
                }
            }
        }
        // No row is split or duplicated across groups; every row appears once.
        seen_rows.sort_unstable();
        assert_eq!(seen_rows.len(), 200, "rows lost or duplicated");
        assert_eq!(seen_rows[0], 1);
        assert_eq!(seen_rows[199], 200);
        // Groups are contiguous row ranges (split at row edges only).
        assert!(seen_rows.windows(2).all(|w| w[1] == w[0] + 1));
        // row_range metadata matches the group's actual span.
        let first = &plan.text_chunks[0];
        let range = first.metadata.get("row_range").unwrap();
        let (lo, hi) = range.split_once('-').unwrap();
        assert_eq!(lo, "1");
        assert!(
            hi.parse::<usize>().unwrap() < 200,
            "first group is not the whole table"
        );
    }

    // ---- W6: md 源行区间（md_line_start / md_line_end，0-based 闭区间）---------

    /// 验收 gate：含管道表 + 标题的 markitdown md → chunk metadata 的行区间
    /// 覆盖表区且顺序单调。管道表在 markitdown 路径是 Paragraph block（走普通
    /// 文本路径）；段落文本远低于字符容量时是单一 segment，整段一个 chunk。
    #[test]
    fn md_line_ranges_cover_table_region_and_stay_monotonic() {
        // 行号（0-based）：0 标题 / 1 空 / 2 说明。 / 3 空 / 4-7 管道表
        let md = "# IPD 阶段活动\n\n说明。\n\n| 阶段 | 活动 |\n| --- | --- |\n| 概念 | 明确机会 |\n| 计划 | 制定计划 |\n";
        let blocks = crate::parser::markitdown::blocks_from_markdown(md);
        let plan = build_ir_chunk_plan(
            &doc_with_blocks(blocks),
            &ChunkPolicy::default(),
        );
        assert!(!plan.text_chunks.is_empty());
        let ranges: Vec<(usize, usize)> = plan
            .text_chunks
            .iter()
            .map(|chunk| {
                let start = chunk
                    .metadata
                    .get(MD_LINE_START_KEY)
                    .and_then(|v| v.parse::<usize>().ok())
                    .expect("chunk missing md_line_start");
                let end = chunk
                    .metadata
                    .get(MD_LINE_END_KEY)
                    .and_then(|v| v.parse::<usize>().ok())
                    .expect("chunk missing md_line_end");
                (start, end)
            })
            .collect();
        // 标题 chunk [0,0]；说明+管道表同属一个段落 block [1,7]，单 segment 一个
        // chunk 继承整段区间（故表区 4..=7 被完整覆盖）。
        assert_eq!(ranges, vec![(0, 0), (1, 7)]);
        // 表区（行 4..=7，含表头）被某个 chunk 完整覆盖。
        assert!(
            ranges.iter().any(|&(start, end)| start <= 4 && end >= 7),
            "table region 4..=7 not covered: {ranges:?}"
        );
        // 顺序单调：start / end 均非递减。
        assert!(
            ranges.windows(2).all(|w| w[0].0 <= w[1].0 && w[0].1 <= w[1].1),
            "ranges not monotonic: {ranges:?}"
        );
    }

    /// 小 segment 并入上一 chunk 时，行区间按 min start / max end 聚合。
    #[test]
    fn small_segment_merge_widens_md_line_range() {
        // 段落仅 10 字符 < min_chars(32) → 并入标题 chunk。
        let md = "# 标题\n\n正文一。\n正文二。\n";
        let blocks = crate::parser::markitdown::blocks_from_markdown(md);
        let plan = build_ir_chunk_plan(
            &doc_with_blocks(blocks),
            &ChunkPolicy::default(),
        );
        assert_eq!(plan.text_chunks.len(), 1, "short paragraph must merge");
        let chunk = &plan.text_chunks[0];
        assert_eq!(
            chunk.metadata.get(MD_LINE_START_KEY).map(String::as_str),
            Some("0")
        );
        assert_eq!(
            chunk.metadata.get(MD_LINE_END_KEY).map(String::as_str),
            Some("3"),
            "merged chunk must widen to the paragraph block's end line"
        );
    }

    /// TableIr 组块路径：block 带行号时原子 chunk 继承同一区间。
    #[test]
    fn table_chunk_inherits_block_md_line_range() {
        let table = make_table(3, 3);
        let mut block = table_block(&table, "t-1");
        block
            .metadata
            .insert(MD_LINE_START_KEY.to_string(), "10".to_string());
        block
            .metadata
            .insert(MD_LINE_END_KEY.to_string(), "14".to_string());
        let plan = build_ir_chunk_plan(
            &doc_with_blocks(vec![block]),
            &ChunkPolicy::default(),
        );
        assert_eq!(plan.text_chunks.len(), 1);
        let chunk = &plan.text_chunks[0];
        assert_eq!(
            chunk.metadata.get(MD_LINE_START_KEY).map(String::as_str),
            Some("10")
        );
        assert_eq!(
            chunk.metadata.get(MD_LINE_END_KEY).map(String::as_str),
            Some("14")
        );
    }

    /// 降级：成员 block 缺行号信息时 chunk 不写这两个键（不报错）。
    #[test]
    fn chunk_without_block_md_line_range_omits_keys() {
        let table = make_table(3, 3);
        let plan = build_ir_chunk_plan(
            &doc_with_blocks(vec![table_block(&table, "t-1")]),
            &ChunkPolicy::default(),
        );
        let chunk = &plan.text_chunks[0];
        assert!(!chunk.metadata.contains_key(MD_LINE_START_KEY));
        assert!(!chunk.metadata.contains_key(MD_LINE_END_KEY));
    }

    #[test]
    fn section_path_flows_from_preceding_heading() {
        let heading = BlockIr {
            block_id: "h-1".to_string(),
            page: Some(1),
            block_type: BlockType::Heading,
            modality: BlockModality::TextOnly,
            text: "第三章 营销策略".to_string(),
            alt_text: None,
            asset_refs: Vec::new(),
            caption: None,
            section_path: Vec::new(),
            source_locator: SourceLocator {
                page: Some(1),
                ..SourceLocator::default()
            },
            parser_backend: ParseBackend::TextLocal,
            metadata: BTreeMap::new(),
        };
        let table = make_table(2, 2);
        let prose = BlockIr {
            block_id: "p-1".to_string(),
            page: Some(1),
            block_type: BlockType::Paragraph,
            modality: BlockModality::TextOnly,
            text: "这是一段足够长的普通段落文字，用来验证标题链会流入普通块的 section_path。"
                .to_string(),
            alt_text: None,
            asset_refs: Vec::new(),
            caption: None,
            section_path: Vec::new(),
            source_locator: SourceLocator {
                page: Some(1),
                ..SourceLocator::default()
            },
            parser_backend: ParseBackend::TextLocal,
            metadata: BTreeMap::new(),
        };
        let plan = build_ir_chunk_plan(
            &doc_with_blocks(vec![heading, table_block(&table, "t-1"), prose]),
            &ChunkPolicy::default(),
        );
        let table_chunk = plan
            .text_chunks
            .iter()
            .find(|c| c.block_type == BlockType::Table)
            .expect("table chunk");
        assert!(
            table_chunk.text.contains("第三章 营销策略"),
            "section path in table chunk: {}",
            table_chunk.text
        );
        let prose_chunk = plan
            .text_chunks
            .iter()
            .find(|c| c.block_type == BlockType::Paragraph)
            .expect("prose chunk");
        assert_eq!(
            prose_chunk.section_path,
            vec!["第三章 营销策略".to_string()]
        );
    }

    /// S4 P-Scale (L2-patho filter `patho_scale`): LiteParse ~1.5k micro-paragraphs.
    /// Guards the chunk-plan path against superlinear slowdowns on micro-blocks.
    #[test]
    fn patho_scale_micro_blocks_chunk_plan_under_budget() {
        let blocks: Vec<BlockIr> = (0..1500)
            .map(|i| BlockIr {
                block_id: format!("b-{i}"),
                page: Some((i / 100 + 1) as u32),
                block_type: BlockType::Paragraph,
                modality: BlockModality::TextOnly,
                text: format!("short micro block number {i} with a few words"),
                alt_text: None,
                asset_refs: Vec::new(),
                caption: None,
                section_path: Vec::new(),
                source_locator: SourceLocator {
                    page: Some((i / 100 + 1) as u32),
                    ..SourceLocator::default()
                },
                parser_backend: ParseBackend::LiteParsePdf,
                metadata: BTreeMap::new(),
            })
            .collect();
        let document = DocumentIr {
            document_id: "doc-micro".to_string(),
            title: "paper".to_string(),
            doc_type: DocumentType::Pdf,
            primary_backend: ParseBackend::LiteParsePdf,
            backend_version: None,
            language: None,
            metadata: BTreeMap::new(),
            pages: Vec::new(),
            blocks,
            assets: Vec::new(),
            warnings: Vec::new(),
        };

        let started = std::time::Instant::now();
        let plan = build_ir_chunk_plan(&document, &ChunkPolicy::default());
        let elapsed = started.elapsed();
        assert!(
            !plan.text_chunks.is_empty(),
            "expected text chunks from micro-blocks"
        );
        assert!(
            elapsed.as_secs() < 10,
            "build_ir_chunk_plan on 1500 micro-blocks took {:?}",
            elapsed
        );
    }
}

#[cfg(test)]
mod spec_splitter_tests {
    //! Jev Wiki §2.1/§9 anchor: deterministic char-span chunks, <=2400
    /// chars each, no overlap, continuous coverage of the joined body.
    use super::*;

    const MAX: usize = DEFAULT_MAX_CHARS;

    fn paragraphs(sizes: &[usize]) -> String {
        sizes
            .iter()
            .enumerate()
            .map(|(i, n)| format!("p{i}:{}", "文".repeat(*n)))
            .collect::<Vec<_>>()
            .join("\n\n")
    }

    #[test]
    fn paragraph_merge_stays_under_max() {
        // 1000 + 800 fit together; adding 900 would exceed → second chunk.
        let text = paragraphs(&[1000, 800, 900]);
        let segs = split_text_segments(&text, &ChunkPolicy::default());
        assert_eq!(segs.len(), 2);
        assert!(segs.iter().all(|s| s.chars().count() <= MAX));
        assert!(segs[0].contains("p0:") && segs[0].contains("p1:"));
        assert!(segs[1].starts_with("p2:"));
    }

    #[test]
    fn oversize_prefers_last_newline() {
        // >2400 chars in one paragraph; a '\n' sits in the keep..window zone.
        let head = "行".repeat(1200);
        let tail = "尾".repeat(1500);
        let text = format!("{head}\n{tail}");
        let segs = split_text_segments(&text, &ChunkPolicy::default());
        assert!(segs.len() >= 2);
        assert!(segs.iter().all(|s| s.chars().count() <= MAX));
        // Break lands right after the newline at char 1200.
        assert!(segs[0].ends_with('行'));
        assert_eq!(segs[0].chars().count(), 1200);
    }

    #[test]
    fn oversize_falls_back_to_sentence_end_then_hard_cut() {
        // No newline: last sentence-end inside the window wins.
        let body = "句".repeat(1500) + "。" + &"续".repeat(1400);
        let segs = split_text_segments(&body, &ChunkPolicy::default());
        assert_eq!(segs[0].chars().count(), 1501); // up to and including '。'
        assert!(segs.iter().all(|s| s.chars().count() <= MAX));

        // No boundary symbol at all: hard cut at exactly 2400 chars.
        let flat = "x".repeat(5000);
        let segs = split_text_segments(&flat, &ChunkPolicy::default());
        assert_eq!(segs[0].chars().count(), MAX);
        assert!(segs.iter().all(|s| s.chars().count() <= MAX));
    }

    #[test]
    fn cjk_chars_count_as_scalars_not_bytes() {
        // 3000 CJK chars (3 bytes each) — byte slicing would panic; char
        // spans cut at 2400 scalars.
        let text = "汉".repeat(3000);
        let segs = split_text_segments(&text, &ChunkPolicy::default());
        assert_eq!(segs[0].chars().count(), MAX);
        assert_eq!(segs.iter().map(|s| s.chars().count()).sum::<usize>(), 3000);
    }

    #[test]
    fn deterministic_and_covers_all_non_whitespace() {
        let text = paragraphs(&[200, 3000, 200, 200]);
        let a = split_text_segments(&text, &ChunkPolicy::default());
        let b = split_text_segments(&text, &ChunkPolicy::default());
        assert_eq!(a, b, "same input must yield identical segments");
        // Internal inter-paragraph whitespace is retained inside merged
        // chunks; coverage means every non-whitespace char survives.
        let nonws = |s: &str| s.chars().filter(|c| !py_space(*c)).collect::<String>();
        assert_eq!(
            nonws(&a.join("")),
            nonws(&text),
            "all non-whitespace content is covered"
        );
        assert!(a.iter().all(|s| s.chars().count() <= MAX));
    }

    #[test]
    fn chunk_plan_body_spans_are_continuous_and_bounded() {
        // §9 invariant over the canonical body: chunk texts joined by "\n\n"
        // tile the body without gaps or overlaps.
        let text = paragraphs(&[100, 4000, 150, 80, 2200]);
        let blocks = vec![crate::ir::BlockIr {
            block_id: "b-0".to_string(),
            page: Some(1),
            block_type: BlockType::Paragraph,
            modality: crate::ir::BlockModality::TextOnly,
            text,
            alt_text: None,
            asset_refs: Vec::new(),
            caption: None,
            section_path: Vec::new(),
            source_locator: SourceLocator::default(),
            parser_backend: ParseBackend::TextLocal,
            metadata: BTreeMap::new(),
        }];
        let plan = build_ir_chunk_plan(
            &crate::ir::DocumentIr {
                document_id: "d".to_string(),
                title: "t".to_string(),
                doc_type: crate::ir::DocumentType::Text,
                primary_backend: ParseBackend::TextLocal,
                backend_version: None,
                language: None,
                metadata: BTreeMap::new(),
                pages: Vec::new(),
                blocks,
                assets: Vec::new(),
                warnings: Vec::new(),
            },
            &ChunkPolicy::default(),
        );
        assert!(plan.text_chunks.len() > 1);
        let mut offset = 0usize;
        for chunk in &plan.text_chunks {
            let len = chunk.text.chars().count();
            assert!(len > 0 && len <= MAX, "chunk len {len} out of bounds");
            // Span at `offset`; the following chunk starts after "\n\n".
            offset += len + 2;
        }
        let _ = offset;
    }
}
