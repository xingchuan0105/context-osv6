//! 最近应用上下文：/chat* 路由变化时记录 {path,label}，
//! 深层页（帮助/用量/设置）的「← 回到」与设置模态关闭回跳以此为锚。
//! SSR 首帧不读 sessionStorage，返回链首帧渲染缺省 /chat 文案。

#[derive(Clone, Debug)]
pub struct AppContextRef {
    pub path: String,
    pub label: String,
}

#[cfg(target_arch = "wasm32")]
const KEY: &str = "cos.lastAppContext";
#[cfg(target_arch = "wasm32")]
const FOCUS_KEY: &str = "cos.returnFocus";

pub fn default_context() -> AppContextRef {
    AppContextRef {
        path: "/chat".to_string(),
        label: crate::i18n::t_now("nav.chats"),
    }
}

#[cfg(target_arch = "wasm32")]
fn session_storage() -> Option<web_sys::Storage> {
    web_sys::window().and_then(|w| w.session_storage().ok().flatten())
}

/// 记录当前应用上下文（仅 wasm；/chat* 页面调用）。
pub fn record_app_context(path: &str, label: &str) {
    #[cfg(target_arch = "wasm32")]
    if let Some(storage) = session_storage() {
        let payload = format!("{}\u{1f}{}", path, label);
        let _ = storage.set_item(KEY, &payload);
    }
    let _ = (path, label);
}

/// 读取最近上下文；无记录或 SSR 时返回缺省 /chat。
pub fn last_app_context() -> AppContextRef {
    #[cfg(target_arch = "wasm32")]
    if let Some(storage) = session_storage() {
        if let Ok(Some(raw)) = storage.get_item(KEY) {
            let mut parts = raw.splitn(2, '\u{1f}');
            let path = parts.next().unwrap_or_default();
            let label = parts.next().unwrap_or_default();
            if path.starts_with("/chat") {
                return AppContextRef {
                    path: path.to_string(),
                    label: if label.is_empty() { crate::i18n::t_now("nav.chats") } else { label.to_string() },
                };
            }
        }
    }
    default_context()
}

/// 请求来源页在下次挂载后把焦点还给指定元素（按 data-testid）。
/// 设置模态关闭回跳后恢复触发器焦点用。
pub fn request_return_focus(test_id: &str) {
    #[cfg(target_arch = "wasm32")]
    if let Some(storage) = session_storage() {
        let _ = storage.set_item(FOCUS_KEY, test_id);
    }
    let _ = test_id;
}

/// 页面挂载后调用一次：若存在归还请求则聚焦目标并清除。
/// 放在 NavigationRail/AppShell 挂载路径上即可覆盖 chat 与深层页。
pub fn restore_return_focus() {
    #[cfg(target_arch = "wasm32")]
    {
        use leptos::prelude::request_animation_frame;
        use wasm_bindgen::JsCast;
        let Some(storage) = session_storage() else { return };
        let Ok(Some(test_id)) = storage.get_item(FOCUS_KEY) else { return };
        let _ = storage.remove_item(FOCUS_KEY);
        request_animation_frame(move || {
            if let Some(el) = web_sys::window()
                .and_then(|w| w.document())
                .and_then(|d| d.query_selector(&format!("[data-testid=\"{test_id}\"]")).ok().flatten())
                .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok())
            {
                let _ = el.focus();
            }
        });
    }
}
