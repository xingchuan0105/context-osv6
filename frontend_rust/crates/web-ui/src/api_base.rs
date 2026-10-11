/// 测试缝：隔离测试用显式 base URL；默认为空字符串（同源 /api/…）。
/// 读取顺序：内存态全局变量（测试注入）→ `?api_base=` URL 参数（发现即写入
/// localStorage；空值为显式复位）→ localStorage。后两条供人工复核跨刷新/跨入口存活。
#[cfg(target_arch = "wasm32")]
pub fn poc_api_base() -> String {
    let Some(window) = web_sys::window() else {
        return String::new();
    };
    if let Some(base) = js_sys::Reflect::get(&window, &wasm_bindgen::JsValue::from_str("__POC_CHAT_API_BASE__"))
        .ok()
        .and_then(|value| value.as_string())
    {
        return base.trim_end_matches('/').to_string();
    }
    let storage = window.local_storage().ok().flatten();
    let url_pair = window.location().search().ok().and_then(|query| {
        query
            .trim_start_matches('?')
            .split('&')
            .find_map(|pair| pair.strip_prefix("api_base=").map(str::to_string))
    });
    if let Some(raw) = url_pair {
        let decoded = js_sys::decode_uri_component(&raw)
            .ok()
            .and_then(|v| v.as_string())
            .unwrap_or_default();
        // `?api_base=` 空值为显式复位：清掉持久化的测试 base，回退同源 /api。
        if decoded.is_empty() {
            if let Some(s) = &storage {
                let _ = s.remove_item("POC_CHAT_API_BASE");
            }
        } else {
            if let Some(s) = &storage {
                let _ = s.set_item("POC_CHAT_API_BASE", &decoded);
            }
            return decoded.trim_end_matches('/').to_string();
        }
    }
    storage
        .and_then(|s| s.get_item("POC_CHAT_API_BASE").ok().flatten())
        .map(|base| base.trim_end_matches('/').to_string())
        .unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn poc_api_base() -> String {
    String::new()
}
