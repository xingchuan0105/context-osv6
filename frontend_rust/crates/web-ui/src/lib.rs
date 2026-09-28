// release 构建下未擦除组件的 view! 嵌套类型深度会超出默认查询深度上限
#![recursion_limit = "512"]

pub mod api_base;
pub mod app;
pub mod auth;
pub mod components;
pub mod i18n;
pub mod reducer;
pub mod routes;
pub mod session;

pub use app::{App, shell};
pub use components::chat::{ChatCanvasModel, PreparedUserTurn, StreamScope};
pub use reducer::{ActivityEntry, ChatTurnState, TurnStatus, reduce_chat_event};
pub use routes::{ROUTE_FAMILIES, SHELL_ENTRY_HREFS, RouteFamily};
pub use session::{
    ActiveConversation, ConversationManager, ConversationMessage, MessageRole, messages_from_wire,
};

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    console_error_panic_hook::set_once();
    leptos::mount::hydrate_body(App);
    // 水合就绪标记：测试与外部脚本可据 `html[data-hydrated]` 等待事件绑定完成。
    if let Some(root) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.document_element())
    {
        let _ = root.set_attribute("data-hydrated", "1");
    }
}
