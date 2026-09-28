use crate::components::ui::{CosButton, CosButtonSize};
use leptos::prelude::*;

/// 脚本加载失败时 JS 侧写入的哨兵 token，用来区分"待验证"与"验证组件坏掉"。
const TURNSTILE_FAILED: &str = "__turnstile_failed__";

#[derive(Clone, Copy)]
pub struct ShareChallenge {
    pub token: RwSignal<String>,
    pub required: RwSignal<bool>,
    pub reset: RwSignal<u64>,
}

impl ShareChallenge {
    pub fn new() -> Self {
        Self {
            token: RwSignal::new(String::new()),
            required: RwSignal::new(true),
            reset: RwSignal::new(0),
        }
    }

    pub fn blocked(self) -> bool {
        self.required.get() && (self.token.get().is_empty() || self.failed())
    }
    pub fn blocked_untracked(self) -> bool {
        self.required.get_untracked() && (self.token.get_untracked().is_empty() || self.failed_untracked())
    }
    /// 验证组件脚本加载失败（区别于"未通过"）。
    pub fn failed(self) -> bool {
        self.required.get() && self.token.get() == TURNSTILE_FAILED
    }
    pub fn failed_untracked(self) -> bool {
        self.required.get_untracked() && self.token.get_untracked() == TURNSTILE_FAILED
    }
    pub fn consume(self) -> Option<String> {
        if !self.required.get_untracked() {
            return None;
        }
        let token = self.token.get_untracked();
        self.token.set(String::new());
        self.reset.update(|n| *n += 1);
        Some(token)
    }
}

#[component]
pub fn Turnstile(challenge: ShareChallenge) -> impl IntoView {
    let auth = expect_context::<RwSignal<String>>();
    let host = NodeRef::<leptos::html::Div>::new();
    let i18n = crate::i18n::use_i18n();
    Effect::new(move |_| {
        let signed_in = !auth.get().is_empty();
        let _ = challenge.reset.get();
        #[cfg(target_arch = "wasm32")]
        if let Some(host) = host.get() {
            let key = web_sys::window()
                .and_then(|w| w.document())
                .and_then(|d| {
                    d.query_selector("meta[name='turnstile-site-key']")
                        .ok()
                        .flatten()
                })
                .and_then(|el| el.get_attribute("content"))
                .unwrap_or_default();
            challenge.token.set(String::new());
            challenge.required.set(!signed_in && !key.is_empty());
            mount(host.as_ref(), if signed_in { "" } else { &key });
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = signed_in;
    });
    on_cleanup(move || {
        #[cfg(target_arch = "wasm32")]
        if let Some(host) = host.get_untracked() {
            unmount(host.as_ref());
        }
    });
    view! {
        <div node_ref=host data-testid="share-turnstile">
            <input type="hidden" on:input=move |event| challenge.token.set(event_target_value(&event))/>
            <div data-challenge-host></div>
            <p role="status" hidden=move || !challenge.blocked() || challenge.failed()>{move || i18n.t("share.challengeRequired")}</p>
            <div hidden=move || !challenge.failed() data-testid="share-turnstile-error">
                <p role="alert" class="chat-error">{move || i18n.t("share.challengeFailed")}</p>
                <CosButton size=CosButtonSize::Sm test_id="share-turnstile-retry"
                    on_click=Callback::new(move |_| challenge.reset.update(|n| *n += 1))>
                    {move || i18n.t("common.retry")}
                </CosButton>
            </div>
        </div>
    }
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(inline_js = r#"
const widgets = new WeakMap();
let loader;
function load() {
  if (window.turnstile) return Promise.resolve(window.turnstile);
  if (!loader) loader = new Promise((resolve, reject) => {
    const script = document.createElement('script');
    script.src = 'https://challenges.cloudflare.com/turnstile/v0/api.js?render=explicit';
    script.async = true;
    script.onload = () => resolve(window.turnstile);
    script.onerror = () => { script.remove(); loader = undefined; reject(new Error('challenge unavailable')); };
    document.head.append(script);
  });
  return loader;
}
export function unmount(host) {
  const state = widgets.get(host);
  if (!state) return;
  widgets.delete(host);
  if (state.id !== undefined) window.turnstile?.remove(state.id);
}
export function mount(host, key) {
  unmount(host);
  if (!key) return;
  const state = {};
  widgets.set(host, state);
  const report = token => {
    if (!host.isConnected || widgets.get(host) !== state) return;
    const input = host.querySelector('input');
    input.value = token;
    input.dispatchEvent(new Event('input', { bubbles: true }));
  };
  load().then(api => {
    if (!host.isConnected || widgets.get(host) !== state) return;
    state.id = api.render(host.querySelector('[data-challenge-host]'), {
      sitekey: key,
      callback: report,
      'expired-callback': () => report(''),
      'error-callback': () => report(''),
    });
  }).catch(() => report('__turnstile_failed__'));
}
"#)]
extern "C" {
    fn mount(host: &wasm_bindgen::JsValue, key: &str);
    fn unmount(host: &wasm_bindgen::JsValue);
}
