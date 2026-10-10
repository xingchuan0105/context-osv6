use crate::api_base::poc_api_base;
use crate::components::icons::{Icon, IconView};
use crate::components::ui::{CosButton, CosButtonSize};
use crate::i18n::use_i18n;
use leptos::prelude::*;
use web_sdk::{read_browser_auth, BrowserRestClient, NotificationRow};

/// 通知数据：菜单徽标与抽屉共用一份状态；未读数在挂载时拉取，
/// 抽屉打开时刷新，标记已读就地更新。
#[derive(Clone, Copy)]
pub struct Notifications {
    pub items: RwSignal<Vec<NotificationRow>>,
    pub loading: RwSignal<bool>,
    pub error: RwSignal<Option<String>>,
    fetched: RwSignal<bool>,
}

impl Notifications {
    pub fn new() -> Self {
        Self {
            items: RwSignal::new(Vec::new()),
            loading: RwSignal::new(false),
            error: RwSignal::new(None),
            fetched: RwSignal::new(false),
        }
    }

    pub fn unread(self) -> usize {
        self.items
            .get()
            .iter()
            .filter(|row| row.read_at.is_none())
            .count()
    }

    fn token(self) -> String {
        read_browser_auth().map(|auth| auth.token).unwrap_or_default()
    }

    pub fn reload(self) {
        let tok = self.token();
        if tok.is_empty() {
            self.items.set(Vec::new());
            return;
        }
        if self.loading.get_untracked() {
            return;
        }
        self.error.set(None);
        self.loading.set(true);
        let state = self;
        leptos::task::spawn_local(async move {
            let client = BrowserRestClient::new(&poc_api_base(), Some(tok));
            match client.list_notifications().await {
                Ok(resp) => {
                    state.items.set(resp.notifications);
                    state.fetched.set(true);
                }
                Err(err) => state.error.set(Some(crate::errors::describe_transport(&err))),
            }
            state.loading.set(false);
        });
    }

    fn mark_read(self, id: String) {
        let tok = self.token();
        if tok.is_empty() {
            return;
        }
        let state = self;
        leptos::task::spawn_local(async move {
            let client = BrowserRestClient::new(&poc_api_base(), Some(tok));
            match client.mark_notification_read(&id).await {
                Ok(()) => state.items.update(|list| {
                    if let Some(row) = list.iter_mut().find(|row| row.id == id) {
                        row.read_at = Some("read".to_string());
                    }
                }),
                Err(err) => state.error.set(Some(crate::errors::describe_transport(&err))),
            }
        });
    }
}

/// §3.3 通知抽屉：从用户菜单「通知」打开，贴 rail 右缘自左滑出。
#[component]
pub fn NotificationDrawer(
    open: RwSignal<bool>,
    state: Notifications,
    trigger: NodeRef<leptos::html::Button>,
) -> impl IntoView {
    let i18n = use_i18n();
    let close_button = NodeRef::<leptos::html::Button>::new();
    #[cfg(not(target_arch = "wasm32"))]
    let _ = trigger;
    let close = move |_| {
        open.set(false);
        request_animation_frame(move || {
            #[cfg(target_arch = "wasm32")]
            if let Some(button) = trigger.get_untracked() {
                let _ = button.focus();
            }
        });
    };
    Effect::new(move |_| {
        if open.get() {
            state.reload();
            // 焦点迁入抽屉：Esc 依赖事件冒泡到 .notify-layer，
            // 且 aria-modal 对话框应持有焦点。
            request_animation_frame(move || {
                #[cfg(target_arch = "wasm32")]
                if let Some(button) = close_button.get_untracked() {
                    let _ = button.focus();
                }
            });
        }
    });
    view! {
        <Show when=move || open.get()>
            <div class="notify-layer" data-testid="notification-drawer-layer"
                on:keydown=move |event: leptos::ev::KeyboardEvent| {
                    if event.key() == "Escape" {
                        event.prevent_default();
                        open.set(false);
                        request_animation_frame(move || {
                            #[cfg(target_arch = "wasm32")]
                            if let Some(button) = trigger.get_untracked() { let _ = button.focus(); }
                        });
                    }
                }>
                <button type="button" class="notify-scrim" tabindex="-1"
                    aria-label=move || i18n.t("notifications.close")
                    on:click=close/>
                <aside class="notify-drawer" role="dialog" aria-modal="true"
                    aria-label=move || i18n.t("notifications.listLabel")
                    data-testid="notification-drawer">
                    <header class="notify-drawer-head">
                        <h2 class="notify-drawer-title">{move || i18n.t("notifications.trigger")}</h2>
                        <button type="button" class="notify-drawer-close"
                            node_ref=close_button
                            aria-label=move || i18n.t("notifications.close")
                            data-testid="notification-drawer-close"
                            on:click=close>
                            <IconView kind=Icon::Close size=16/>
                        </button>
                    </header>
                    {move || {
                        if state.loading.get() && !state.fetched.get() {
                            view! { <p class="app-notify-empty" data-testid="notification-loading">{i18n.t("notifications.loading")}</p> }.into_any()
                        } else if let Some(message) = state.error.get() {
                            view! {
                                <div data-testid="notification-error">
                                    <p role="alert">{message}</p>
                                    <CosButton size=CosButtonSize::Sm on_click=Callback::new(move |_| state.reload())>
                                        {move || i18n.t("common.retry")}
                                    </CosButton>
                                </div>
                            }.into_any()
                        } else if state.items.get().is_empty() {
                            view! {
                                <div class="app-notify-empty" data-testid="notification-empty">
                                    <strong>{i18n.t("notifications.emptyTitle")}</strong>
                                    <p>{i18n.t("notifications.emptyBody")}</p>
                                </div>
                            }.into_any()
                        } else {
                            view! {
                                <ul class="app-notify-list">
                                    <For
                                        each=move || state.items.get()
                                        key=|row| (row.id.clone(), row.read_at.clone())
                                        children=move |row| {
                                            let id = row.id.clone();
                                            let unread = row.read_at.is_none();
                                            view! {
                                                <li class=if unread { "app-notify-item is-unread" } else { "app-notify-item" }
                                                    data-testid="notification-item">
                                                    <CosButton size=CosButtonSize::Sm block=true on_click=Callback::new(move |_| state.mark_read(id.clone()))>
                                                        <strong>{row.title.clone()}</strong>
                                                        <span>{row.body.clone()}</span>
                                                    </CosButton>
                                                </li>
                                            }
                                        }
                                    />
                                </ul>
                            }.into_any()
                        }
                    }}
                </aside>
            </div>
        </Show>
    }
}
