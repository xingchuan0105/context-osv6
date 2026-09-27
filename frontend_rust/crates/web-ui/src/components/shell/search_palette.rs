use crate::components::icons::{Icon, IconView};
use crate::i18n::use_i18n;
use contracts::workspaces::{ChatSession, ConversationScopeKind, Workspace};
use leptos::prelude::*;
use leptos_router::NavigateOptions;
use leptos_router::hooks::use_navigate;

/// 全局搜索面板：rail 头部搜索图标或 Cmd/Ctrl+K 唤起。
/// 数据源为已加载的项目与会话列表，客户端本地匹配，不新增端点。
/// 键盘：↑↓ 移动、Enter 跳转、Esc 关闭（listbox/aria-activedescendant 语义）。
#[component]
pub fn SearchPalette(
    open: RwSignal<bool>,
    projects: Signal<Vec<Workspace>>,
    sessions: Signal<Vec<ChatSession>>,
) -> impl IntoView {
    let i18n = use_i18n();
    let navigate = use_navigate();
    let host = NodeRef::<leptos::html::Dialog>::new();
    let input_ref = NodeRef::<leptos::html::Input>::new();
    let query = RwSignal::new(String::new());
    let active_idx = RwSignal::new(0_usize);

    // Cmd/Ctrl+K 全局唤起；输入控件内不劫持。
    #[cfg(target_arch = "wasm32")]
    {
        let listener = window_event_listener(leptos::ev::keydown, move |ev| {
            if ev.default_prevented() || !(ev.meta_key() || ev.ctrl_key()) || ev.key() != "k" {
                return;
            }
            ev.prevent_default();
            open.update(|v| *v = !*v);
        });
        on_cleanup(move || listener.remove());
    }

    #[derive(Clone)]
    enum Hit {
        Project { id: String, name: String },
        Session { id: String, workspace_id: Option<String>, title: String },
    }
    impl Hit {
        fn label(&self) -> &str {
            match self {
                Hit::Project { name, .. } => name,
                Hit::Session { title, .. } => title,
            }
        }
    }

    let hits = Signal::derive(move || {
        let needle = query.get().trim().to_lowercase();
        let match_text = |text: &str| needle.is_empty() || text.to_lowercase().contains(&needle);
        let projects = projects
            .get()
            .into_iter()
            .filter(|ws| match_text(&project_title(&i18n, ws)))
            .take(if needle.is_empty() { 4 } else { 8 })
            .map(|ws| Hit::Project { name: project_title(&i18n, &ws), id: ws.id.clone() });
        let sessions = sessions
            .get()
            .into_iter()
            .filter(|s| match_text(&session_title(&i18n, s)))
            .take(if needle.is_empty() { 8 } else { 16 })
            .map(|s| Hit::Session {
                title: session_title(&i18n, &s),
                id: s.id.clone(),
                workspace_id: (s.scope_kind == ConversationScopeKind::Workspace)
                    .then(|| s.workspace_id.clone())
                    .flatten(),
            });
        projects.chain(sessions).collect::<Vec<_>>()
    });

    // 打开时：记录触发元素、清查询、复位高亮、弹窗 + 聚焦输入框；关闭时归还焦点。
    #[cfg(target_arch = "wasm32")]
    let last_focus = StoredValue::new_local(None::<web_sys::HtmlElement>);
    Effect::new(move |_| {
        let visible = open.get();
        #[cfg(target_arch = "wasm32")]
        if let Some(dialog) = host.get() {
            if visible && !dialog.open() {
                let trigger = web_sys::window()
                    .and_then(|w| w.document())
                    .and_then(|d| d.active_element())
                    .and_then(|el| wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlElement>(el).ok());
                last_focus.set_value(trigger);
                let _ = dialog.show_modal();
                query.set(String::new());
                active_idx.set(0);
                if let Some(input) = input_ref.get_untracked() {
                    let _ = input.focus();
                }
            } else if !visible && dialog.open() {
                dialog.close();
                if let Some(el) = last_focus.get_value() {
                    let _ = el.focus();
                }
                last_focus.set_value(None);
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = visible;
    });
    // 结果集变化时高亮回落到首项。
    Effect::new(move |_| {
        let n = hits.with(|list| list.len());
        if active_idx.get_untracked() >= n {
            active_idx.set(0);
        }
    });

    let choose = Callback::new(move |idx: usize| {
        let hit = hits.with_untracked(|list| list.get(idx).cloned());
        let Some(hit) = hit else { return };
        open.set(false);
        let url = match hit {
            Hit::Project { id, .. } => format!("/chat/p/{id}?panel=sources"),
            Hit::Session { id, workspace_id, .. } => match workspace_id {
                Some(ws) => format!("/chat/p/{ws}/{id}"),
                None => format!("/chat/{id}"),
            },
        };
        navigate(&url, NavigateOptions { scroll: false, ..Default::default() });
    });

    let on_key = move |ev: leptos::ev::KeyboardEvent| {
        let len = hits.with_untracked(|list| list.len());
        match ev.key().as_str() {
            "ArrowDown" => {
                ev.prevent_default();
                if len > 0 {
                    active_idx.update(|i| *i = (*i + 1) % len);
                }
            }
            "ArrowUp" => {
                ev.prevent_default();
                if len > 0 {
                    active_idx.update(|i| *i = (*i + len - 1) % len);
                }
            }
            "Enter" => {
                ev.prevent_default();
                choose.run(active_idx.get_untracked());
            }
            _ => {}
        }
    };

    let project_count = move || {
        hits.with(|list| {
            list.iter()
                .take_while(|hit| matches!(hit, Hit::Project { .. }))
                .count()
        })
    };

    view! {
        <dialog class="search-palette" node_ref=host data-testid="search-palette"
            aria-label=move || i18n.t("nav.search")
            on:cancel=move |ev: leptos::ev::Event| { ev.prevent_default(); open.set(false); }
            on:click=move |ev| {
                #[cfg(target_arch = "wasm32")]
                if let Some(dialog) = host.get_untracked() {
                    let rect = dialog.get_bounding_client_rect();
                    let (x, y) = (ev.client_x() as f64, ev.client_y() as f64);
                    if x < rect.left() || x > rect.right() || y < rect.top() || y > rect.bottom() {
                        open.set(false);
                    }
                }
                #[cfg(not(target_arch = "wasm32"))]
                let _ = ev;
            }>
            <div class="search-palette-input-row">
                <IconView kind=Icon::Search size=16/>
                <input
                    type="text"
                    class="search-palette-input"
                    node_ref=input_ref
                    data-testid="search-palette-input"
                    placeholder=move || i18n.t("nav.searchPlaceholder")
                    role="combobox"
                    aria-expanded="true"
                    aria-controls="search-palette-results"
                    aria-activedescendant=move || {
                        hits.with(|list| if list.is_empty() { String::new() } else { format!("palette-opt-{}", active_idx.get()) })
                    }
                    prop:value=move || query.get()
                    on:input=move |ev| query.set(event_target_value(&ev))
                    on:keydown=on_key
                />
            </div>
            <ul class="search-palette-results" id="search-palette-results" role="listbox" data-testid="search-palette-results">
                {move || {
                    let list = hits.get();
                    if list.is_empty() {
                        return view! { <li class="search-palette-empty" data-testid="search-empty">{i18n.t("nav.noResults")}</li> }.into_any();
                    }
                    let boundary = project_count();
                    list.into_iter()
                        .enumerate()
                        .map(|(idx, hit)| {
                            let group_header = (idx == 0).then(|| i18n.t("nav.projects"))
                                .or(if idx == boundary { Some(i18n.t("nav.chats")) } else { None });
                            view! {
                                {group_header.map(|text| view! { <li class="search-palette-group" aria-hidden="true">{text}</li> })}
                                <li
                                    class="search-palette-item"
                                    id=format!("palette-opt-{idx}")
                                    role="option"
                                    aria-selected=move || (active_idx.get() == idx).to_string()
                                    data-active=move || (active_idx.get() == idx).to_string()
                                    data-testid="search-palette-item"
                                    on:click=move |_| choose.run(idx)
                                    on:mousemove=move |_| active_idx.set(idx)
                                >
                                    {hit.label().to_string()}
                                </li>
                            }
                        })
                        .collect_view()
                        .into_any()
                }}
            </ul>
        </dialog>
    }
}

fn project_title(i18n: &crate::i18n::I18n, ws: &Workspace) -> String {
    crate::components::project::project_display_name(i18n, ws)
}

fn session_title(i18n: &crate::i18n::I18n, s: &ChatSession) -> String {
    s.title
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| i18n.t("chat.untitled"))
}
