//! D2 文档状态推送流：`GET /api/v1/documents/{id}/status/stream` 的消费端。
//! 后端把 PG `doc_status` NOTIFY 转 SSE；订阅即发 `snapshot`，之后按
//! `status` 事件推进，文档到终态后服务端关闭流。消费端断流/出错交回
//! 调用方降级（面板回落 5s 轮询）。

use crate::transport::{Cancellation, TransportError};
use contracts::documents::DocumentStatusEvent;
use futures_util::Stream;
use std::pin::Pin;

pub type DocumentStatusStream = Pin<Box<dyn Stream<Item = Result<DocumentStatusEvent, TransportError>>>>;

pub fn document_status_stream_url(base_url: &str, document_id: &str) -> String {
    format!(
        "{}/api/v1/documents/{}/status/stream",
        crate::conversation_api::trim_base_url(base_url),
        crate::conversation_api::encode_path_segment(document_id)
    )
}

#[cfg(not(target_arch = "wasm32"))]
pub async fn open_document_status_stream(
    _base_url: &str,
    _token: Option<String>,
    _document_id: &str,
    _cancellation: Cancellation,
) -> Result<DocumentStatusStream, TransportError> {
    Err(TransportError::Unavailable(
        "document status stream only exists on wasm32 browser targets".to_string(),
    ))
}

#[cfg(target_arch = "wasm32")]
pub async fn open_document_status_stream(
    base_url: &str,
    token: Option<String>,
    document_id: &str,
    cancellation: Cancellation,
) -> Result<DocumentStatusStream, TransportError> {
    use crate::browser_transport::wasm_fetch::{
        AbortOnDrop, describe_js, is_abort_error, network_error, read_bounded_text,
    };
    use crate::transport::extract_error_message;
    use futures_util::future::{Either, select};
    use futures_util::{StreamExt, pin_mut};
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;
    use web_sys::{AbortController, Headers, Request, RequestInit, RequestMode, Response};

    if cancellation.is_cancelled() {
        return Err(TransportError::Cancelled);
    }
    let headers = Headers::new().map_err(network_error)?;
    headers
        .set("Accept", "text/event-stream")
        .map_err(network_error)?;
    if let Some(token) = token.as_deref().filter(|t| !t.is_empty()) {
        headers
            .set("Authorization", &format!("Bearer {token}"))
            .map_err(network_error)?;
    }
    let controller = AbortController::new().map_err(network_error)?;
    let init = RequestInit::new();
    init.set_method("GET");
    init.set_mode(RequestMode::Cors);
    init.set_headers_headers(&headers);
    init.set_signal(Some(&controller.signal()));

    let window = web_sys::window()
        .ok_or_else(|| TransportError::Unavailable("no window object".to_string()))?;
    let request =
        Request::new_with_str_and_init(&document_status_stream_url(base_url, document_id), &init)
            .map_err(network_error)?;
    let response: Response = JsFuture::from(window.fetch_with_request(&request))
        .await
        .map_err(|error| {
            if is_abort_error(&error) || cancellation.is_cancelled() {
                TransportError::Cancelled
            } else {
                network_error(error)
            }
        })?
        .dyn_into()
        .map_err(network_error)?;

    let status = response.status();
    if !(200..=299).contains(&status) {
        let body_text = read_bounded_text(&response).await;
        return Err(TransportError::from_http_status(
            status,
            extract_error_message(&body_text),
        ));
    }
    let raw_body = response.body().ok_or(TransportError::EmptyBody)?;
    let cancel_for_map = cancellation.clone();
    let byte_stream = wasm_streams::ReadableStream::from_raw(raw_body)
        .into_stream()
        .map(move |item| match item {
            Ok(value) => Ok(js_sys::Uint8Array::new(&value).to_vec()),
            Err(error) => {
                if cancel_for_map.is_cancelled() || is_abort_error(&error) {
                    Err(TransportError::Cancelled)
                } else {
                    Err(TransportError::Interrupted(describe_js(&error)))
                }
            }
        });

    Ok(Box::pin(async_stream::stream! {
        let _abort_guard = AbortOnDrop(Some(controller));
        let mut parser = SseDataParser::default();
        pin_mut!(byte_stream);
        loop {
            let next = byte_stream.next();
            let cancelled = cancellation.cancelled();
            pin_mut!(next);
            pin_mut!(cancelled);
            match select(next, cancelled).await {
                Either::Left((Some(Ok(bytes)), _)) => {
                    for data in parser.push(&bytes) {
                        match serde_json::from_str::<DocumentStatusEvent>(&data) {
                            Ok(event) => yield Ok(event),
                            Err(_) => {
                                yield Err(TransportError::Framing(
                                    "invalid document status event".into(),
                                ));
                                return;
                            }
                        }
                    }
                }
                Either::Left((Some(Err(error)), _)) => {
                    yield Err(error);
                    return;
                }
                Either::Left((None, _)) => return,
                Either::Right(((), _)) => {
                    yield Err(TransportError::Cancelled);
                    return;
                }
            }
        }
    }))
}

/// 通用 SSE `data:` 载荷增量解析：按空行分块，同块内多个 `data:` 行按规范
/// 用换行拼接；`event:`、`id:` 与 keepalive 注释行忽略（两类事件载荷同构）。
/// 仅 wasm 消费端与测试使用。
#[cfg(any(target_arch = "wasm32", test))]
#[derive(Default)]
struct SseDataParser {
    pending_bytes: Vec<u8>,
    line_buf: String,
    data_lines: Vec<String>,
}

#[cfg(any(target_arch = "wasm32", test))]
impl SseDataParser {
    fn push(&mut self, bytes: &[u8]) -> Vec<String> {
        self.pending_bytes.extend_from_slice(bytes);
        let text = self.take_valid_utf8();
        self.line_buf.push_str(&text);

        let mut done = Vec::new();
        while let Some(newline) = self.line_buf.find('\n') {
            let mut line = self.line_buf.drain(..=newline).collect::<String>();
            line.pop();
            if line.ends_with('\r') {
                line.pop();
            }
            if line.is_empty() {
                if !self.data_lines.is_empty() {
                    done.push(self.data_lines.join("\n"));
                    self.data_lines.clear();
                }
            } else if let Some(data) = line.strip_prefix("data:") {
                self.data_lines
                    .push(data.strip_prefix(' ').unwrap_or(data).to_string());
            }
        }
        done
    }

    /// UTF-8 安全前缀：分块可能切断多字节序列，只消费完整前缀，尾部留待下块。
    fn take_valid_utf8(&mut self) -> String {
        match std::str::from_utf8(&self.pending_bytes) {
            Ok(valid) => {
                let text = valid.to_string();
                self.pending_bytes.clear();
                text
            }
            Err(err) => {
                let up_to = err.valid_up_to();
                if up_to == 0 {
                    return String::new();
                }
                String::from_utf8(self.pending_bytes.drain(..up_to).collect()).unwrap_or_default()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::SseDataParser;

    #[test]
    fn parses_snapshot_and_status_frames() {
        let mut parser = SseDataParser::default();
        let chunks = [
            b"event: snapshot\ndata: {\"document_id\":\"d1\",\"status\":\"processing\"}\n\n".to_vec(),
            b": keep-alive\n\nevent: status\ndata: {\"document_id\":\"d1\",\"status\":\"completed\"}\n\n".to_vec(),
        ];
        let events: Vec<String> = chunks.iter().flat_map(|c| parser.push(c)).collect();
        assert_eq!(events.len(), 2);
        assert!(events[0].contains("\"processing\""));
        assert!(events[1].contains("\"completed\""));
    }

    #[test]
    fn tolerates_chunk_split_mid_frame_and_utf8() {
        let mut parser = SseDataParser::default();
        let frame = "data: {\"document_id\":\"d1\",\"status\":\"process中ing\"}\n\n";
        let bytes = frame.as_bytes();
        // 在多字节字符中间切开
        let split = bytes
            .windows(1)
            .position(|w| w == b"\xE4".as_slice())
            .unwrap_or(20);
        assert!(parser.push(&bytes[..split]).is_empty());
        let events = parser.push(&bytes[split..]);
        assert_eq!(events.len(), 1);
        assert!(events[0].contains("process中ing"));
    }

    #[test]
    fn joins_multi_line_data_and_ignores_event_field() {
        let mut parser = SseDataParser::default();
        let events = parser.push(b"event: status\nid: 9\ndata: {\"a\":1,\ndata: \"b\":2}\n\n");
        assert_eq!(events, vec!["{\"a\":1,\n\"b\":2}".to_string()]);
    }
}
