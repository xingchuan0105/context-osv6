use std::collections::{HashMap, HashSet};

use serde_json::Value;

use crate::markdown::{is_safe_href, render_assistant_markdown};

/// 助手答案里的一条来源（从 citations 事件 / Done payload 的 JSON 读出）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CitationView {
    pub citation_id: i64,
    pub doc_id: String,
    pub chunk_id: Option<String>,
    pub doc_name: String,
    pub preview: Option<String>,
    pub layer: Option<String>,
    pub chunk_type: Option<String>,
    pub page: Option<i64>,
    pub url: Option<String>,
    pub tombstone: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceCard {
    pub key: String,
    pub seq: u32,
    pub title: String,
    pub preview: String,
    pub href: Option<String>,
    /// doc 类引用的文档 id（web 引用的 doc_id 是 URL，不下发）。
    pub doc_id: Option<String>,
    pub page: Option<i64>,
    pub tombstone: bool,
}

/// 渲染期注入的本地化文案（SDK 不持有 i18n，由调用方按 locale 传入）。
#[derive(Debug, Clone)]
pub struct AnswerLabels {
    /// 代码块复制按钮文案。
    pub copy_label: String,
    /// 来源兜底名 / chip aria-label 前缀（如 "来源" / "Source"）。
    pub source_label: String,
    /// 墓碑 chip 的 aria-label。
    pub source_deleted_label: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderedAnswer {
    pub html: String,
    pub cards: Vec<SourceCard>,
}

impl CitationView {
    pub fn from_value(value: &Value) -> Self {
        let doc_id = json_string(value, "doc_id");
        let locator_url = value
            .get("source_locator")
            .and_then(|locator| locator.get("url"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|url| is_safe_href(url))
            .map(str::to_string);
        let url = locator_url.or_else(|| is_safe_href(&doc_id).then(|| doc_id.clone()));
        let doc_name = {
            let name = json_string(value, "doc_name");
            if name.is_empty() {
                json_string(value, "title")
            } else {
                name
            }
        };
        Self {
            citation_id: json_i64(value, "citation_id"),
            chunk_id: json_opt_string(value, "chunk_id"),
            doc_id,
            doc_name,
            preview: json_opt_string(value, "preview"),
            layer: json_opt_string(value, "layer"),
            chunk_type: json_opt_string(value, "chunk_type"),
            page: value.get("page").and_then(|v| {
                v.as_i64().or_else(|| v.as_u64().map(|n| n as i64))
            }),
            url,
            tombstone: value
                .get("citation_status")
                .and_then(Value::as_str)
                .is_some_and(|status| status == "source_deleted"),
        }
    }

    pub fn identity_key(&self) -> String {
        if let Some(chunk_id) = self
            .chunk_id
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            return safe_key(&format!("doc:{chunk_id}"));
        }
        if let Some(url) = &self.url {
            return safe_key(&format!("web:{url}"));
        }
        safe_key(&format!("id:{}", self.citation_id))
    }

    fn title(&self, labels: &AnswerLabels) -> String {
        let name = self.doc_name.trim();
        // doc_name 可能是内部 id（doc_id 或读窗 chunk_id）——不上屏，回落通用标签
        if name.is_empty()
            || name == self.doc_id
            || self.chunk_id.as_deref() == Some(name)
        {
            labels.source_label.clone()
        } else {
            name.to_string()
        }
    }

    fn to_card(&self, seq: u32, labels: &AnswerLabels) -> SourceCard {
        SourceCard {
            key: self.identity_key(),
            seq,
            title: self.title(labels),
            preview: self.preview.as_deref().unwrap_or("").trim().to_string(),
            href: self.url.clone(),
            doc_id: (self.chunk_id.is_some() && !self.doc_id.is_empty())
                .then(|| self.doc_id.clone()),
            page: self.page,
            tombstone: self.tombstone,
        }
    }
}

/// 先把引用 marker 换成占位符，再走 Markdown，最后注入我们生成的 chip。
/// `[[image:…]]` 本层不处理。
pub fn render_assistant_answer(
    src: &str,
    citations: &[CitationView],
    labels: &AnswerLabels,
) -> RenderedAnswer {
    if src.is_empty() && citations.is_empty() {
        return RenderedAnswer {
            html: String::new(),
            cards: Vec::new(),
        };
    }
    let (tokenized, chips, mut next_seq, mut seq_by_key) = tokenize_markers(src, citations, labels);
    let mut html = render_assistant_markdown(&tokenized, &labels.copy_label);
    for (index, chip) in chips.iter().enumerate() {
        let token = format!("CITATIONTOKEN{index}END");
        html = html.replace(&token, &chip.html);
    }

    let mut cards = Vec::new();
    let mut seen = HashSet::new();
    for chip in &chips {
        let Some(key) = &chip.key else {
            continue;
        };
        if !seen.insert(key.clone()) {
            continue;
        }
        if let Some(citation) = citations.iter().find(|citation| citation.identity_key() == *key)
        {
            cards.push(citation.to_card(chip.seq, labels));
        }
    }
    for citation in citations {
        let key = citation.identity_key();
        if !seen.insert(key.clone()) {
            continue;
        }
        let seq = *seq_by_key.entry(key).or_insert_with(|| {
            let seq = next_seq;
            next_seq += 1;
            seq
        });
        cards.push(citation.to_card(seq, labels));
    }

    RenderedAnswer { html, cards }
}

struct PendingChip {
    html: String,
    seq: u32,
    key: Option<String>,
}

struct ParsedMarker<'a> {
    chunk_id: Option<String>,
    number: Option<String>,
    rest: &'a str,
}

fn tokenize_markers<'a>(
    src: &'a str,
    citations: &[CitationView],
    labels: &AnswerLabels,
) -> (String, Vec<PendingChip>, u32, HashMap<String, u32>) {
    let mut out = String::with_capacity(src.len());
    let mut chips = Vec::new();
    let mut seq_by_key = HashMap::new();
    let mut next_seq = 1_u32;
    let mut rest = src;

    while !rest.is_empty() {
        if rest.starts_with("[[image:") {
            if let Some(end) = rest.find("]]") {
                out.push_str(&rest[..end + 2]);
                rest = &rest[end + 2..];
                continue;
            }
        }
        if let Some(marker) = parse_marker(rest) {
            let chip = resolve_chip(&marker, citations, &mut seq_by_key, &mut next_seq, labels);
            out.push_str(&format!("CITATIONTOKEN{}END", chips.len()));
            chips.push(chip);
            rest = marker.rest;
            continue;
        }
        let ch = rest.chars().next().expect("rest is non-empty");
        out.push(ch);
        rest = &rest[ch.len_utf8()..];
    }

    (out, chips, next_seq, seq_by_key)
}

fn parse_marker(rest: &str) -> Option<ParsedMarker<'_>> {
    if let Some(after) = rest.strip_prefix("[[cite:") {
        let (id, rest) = split_until(after, "]]")?;
        if id.is_empty() {
            return None;
        }
        return Some(ParsedMarker {
            chunk_id: Some(id.to_string()),
            number: None,
            rest,
        });
    }
    if let Some(after) = rest.strip_prefix("[[web:") {
        let (id, rest) = split_digits(after, "]]")?;
        return Some(ParsedMarker {
            chunk_id: None,
            number: Some(id),
            rest,
        });
    }
    if let Some(after) = rest.strip_prefix("[[") {
        let (id, rest) = split_digits(after, "]]")?;
        return Some(ParsedMarker {
            chunk_id: None,
            number: Some(id),
            rest,
        });
    }
    if let Some(after) = rest.strip_prefix("[web:") {
        let (id, rest) = split_digits(after, "]")?;
        return Some(ParsedMarker {
            chunk_id: None,
            number: Some(id),
            rest,
        });
    }
    if let Some(after) = rest.strip_prefix("[citation:") {
        let (id, rest) = split_digits(after, "]")?;
        return Some(ParsedMarker {
            chunk_id: None,
            number: Some(id),
            rest,
        });
    }
    if let Some(after) = rest.strip_prefix("[") {
        let (id, rest) = split_digits(after, "]")?;
        return Some(ParsedMarker {
            chunk_id: None,
            number: Some(id),
            rest,
        });
    }
    None
}

fn split_until<'a>(input: &'a str, delim: &str) -> Option<(&'a str, &'a str)> {
    let index = input.find(delim)?;
    Some((input[..index].trim(), &input[index + delim.len()..]))
}

fn split_digits<'a>(input: &'a str, delim: &str) -> Option<(String, &'a str)> {
    let index = input.find(delim)?;
    let inner = input[..index].trim();
    if inner.is_empty() || !inner.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    Some((inner.to_string(), &input[index + delim.len()..]))
}

fn resolve_chip(
    marker: &ParsedMarker<'_>,
    citations: &[CitationView],
    seq_by_key: &mut HashMap<String, u32>,
    next_seq: &mut u32,
    labels: &AnswerLabels,
) -> PendingChip {
    if let Some(citation) = resolve_citation(marker, citations) {
        let key = citation.identity_key();
        let seq = *seq_by_key.entry(key.clone()).or_insert_with(|| {
            let seq = *next_seq;
            *next_seq += 1;
            seq
        });
        let doc_id = citation
            .chunk_id
            .is_some()
            .then_some(citation.doc_id.as_str())
            .filter(|id| !id.is_empty());
        PendingChip {
            html: chip_html(
                seq,
                Some(&key),
                &citation.title(labels),
                doc_id,
                citation.url.as_deref(),
                citation.tombstone,
                labels,
            ),
            seq,
            key: Some(key),
        }
    } else {
        let fallback_key = marker
            .chunk_id
            .as_deref()
            .map(|chunk| format!("cite:{chunk}"))
            .or_else(|| {
                marker
                    .number
                    .as_deref()
                    .map(|number| format!("obs:{number}"))
            })
            .unwrap_or_else(|| "obs".to_string());
        let seq = *seq_by_key
            .entry(format!("fallback:{fallback_key}"))
            .or_insert_with(|| {
                let seq = *next_seq;
                *next_seq += 1;
                seq
            });
        PendingChip {
            html: chip_html(seq, None, "", None, None, false, labels),
            seq,
            key: None,
        }
    }
}

fn resolve_citation<'a>(
    marker: &ParsedMarker<'_>,
    citations: &'a [CitationView],
) -> Option<&'a CitationView> {
    if let Some(chunk_id) = marker
        .chunk_id
        .as_deref()
        .map(str::trim)
        .filter(|id| !id.is_empty())
    {
        if let Some(hit) = citations.iter().find(|citation| {
            citation
                .chunk_id
                .as_deref()
                .map(str::trim)
                .is_some_and(|id| id == chunk_id)
        }) {
            return Some(hit);
        }
    }
    let raw = marker.number.as_deref()?;
    let number: i64 = raw.parse().ok()?;
    if number < 1 {
        return None;
    }
    let web = citations.iter().find(|citation| {
        citation.citation_id == number
            && (citation.layer.as_deref() == Some("search")
                || citation.chunk_type.as_deref() == Some("web"))
    });
    if web.is_some() {
        return web;
    }
    if let Some(hit) = citations
        .iter()
        .find(|citation| citation.citation_id == number)
    {
        return Some(hit);
    }
    citations.get(usize::try_from(number).ok()?.checked_sub(1)?)
}

fn chip_html(
    seq: u32,
    key: Option<&str>,
    title: &str,
    doc_id: Option<&str>,
    url: Option<&str>,
    tombstone: bool,
    labels: &AnswerLabels,
) -> String {
    let seq_text = escape_text(&seq.to_string());
    match key {
        Some(key) if tombstone => format!(
            "<button type=\"button\" class=\"chat-cite-chip\" data-cite-key=\"{}\" data-testid=\"citation-chip\" disabled aria-label=\"{}\">{}</button>",
            escape_attr(key),
            escape_attr(&labels.source_deleted_label),
            seq_text
        ),
        Some(key) => {
            let label = if title.is_empty() || title == labels.source_label.as_str() {
                format!("{} {seq}", labels.source_label)
            } else {
                format!("{} {seq} {title}", labels.source_label)
            };
            let doc_attr = doc_id
                .map(|id| format!(" data-cite-doc=\"{}\"", escape_attr(id)))
                .unwrap_or_default();
            // Web sources carry their URL so a chip click can open the page
            // directly instead of hunting for the card in the citation list.
            let url_attr = url
                .map(|href| format!(" data-cite-url=\"{}\"", escape_attr(href)))
                .unwrap_or_default();
            format!(
                "<button type=\"button\" class=\"chat-cite-chip\" data-cite-key=\"{}\"{doc_attr}{url_attr} data-testid=\"citation-chip\" aria-label=\"{}\">{}</button>",
                escape_attr(key),
                escape_attr(&label),
                seq_text
            )
        }
        None => format!(
            "<span class=\"chat-cite-chip chat-cite-chip-fallback\" data-testid=\"citation-chip\">{seq_text}</span>"
        ),
    }
}

fn json_string(value: &Value, field: &str) -> String {
    value
        .get(field)
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

fn json_opt_string(value: &Value, field: &str) -> Option<String> {
    value
        .get(field)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn json_i64(value: &Value, field: &str) -> i64 {
    let Some(raw) = value.get(field) else {
        return 0;
    };
    raw.as_i64()
        .or_else(|| raw.as_u64().map(|n| n as i64))
        .or_else(|| raw.as_str()?.parse().ok())
        .unwrap_or(0)
}

fn safe_key(raw: &str) -> String {
    let key: String = raw
        .chars()
        .filter(|c| {
            c.is_ascii_alphanumeric()
                || matches!(c, ':' | '.' | '_' | '-' | '/' | '?' | '=' | '&' | '%')
        })
        .collect();
    if key.is_empty() {
        "cite".to_string()
    } else {
        key
    }
}

fn escape_attr(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn escape_text(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
