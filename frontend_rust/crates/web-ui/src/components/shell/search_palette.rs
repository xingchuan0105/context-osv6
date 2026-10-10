use crate::api_base::poc_api_base;
use crate::components::icons::{Icon, IconView};
use crate::i18n::use_i18n;
use contracts::workspaces::{ChatSession, ConversationScopeKind, Workspace};
use leptos::prelude::*;
use leptos_router::NavigateOptions;
use leptos_router::hooks::use_navigate;
use web_sdk::BrowserRestClient;

/// 全局搜索面板：rail 头部搜索图标或 Cmd/Ctrl+K 唤起。
/// 数据源为已加载的项目与会话列表，客户端本地匹配，不新增端点。
/// 分组：项目 / 对话 / 命令；空查询显示最近 5 条会话与全部常用命令。
/// 键盘：↑↓ 移动、Enter 跳转、Esc 关闭（listbox/aria-activedescendant 语义）。
#[component]
pub fn SearchPalette(
    open: RwSignal<bool>,
    projects: Signal<Vec<Workspace>>,
    sessions: Signal<Vec<ChatSession>>,
) -> impl IntoView {
    let i18n = use_i18n();
    let navigate = use_navigate();
    let token = expect_context::<RwSignal<String>>();
    let host = NodeRef::<leptos::html::Dialog>::new();
    let input_ref = NodeRef::<leptos::html::Input>::new();
    let query = RwSignal::new(String::new());
    let active_idx = RwSignal::new(0_usize);
    let busy = RwSignal::new(false);
    let palette_error = RwSignal::new(None::<String>);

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
    enum Command {
        NewChat,
        NewProject,
        Settings,
        Usage,
        Shares,
    }

    #[derive(Clone)]
    enum Hit {
        Project { id: String, name: String },
        Session { id: String, workspace_id: Option<String>, title: String },
        Command(Command, String),
    }
    impl Hit {
        fn label(&self) -> &str {
            match self {
                Hit::Project { name, .. } => name,
                Hit::Session { title, .. } => title,
                Hit::Command(_, label) => label,
            }
        }
    }

    let commands = move || {
        vec![
            Hit::Command(Command::NewChat, i18n.t("nav.cmdNewChat")),
            Hit::Command(Command::NewProject, i18n.t("nav.cmdNewProject")),
            Hit::Command(Command::Settings, i18n.t("nav.cmdSettings")),
            Hit::Command(Command::Usage, i18n.t("nav.cmdUsage")),
            Hit::Command(Command::Shares, i18n.t("nav.cmdShares")),
        ]
    };

    // 分组顺序：项目 → 会话 → 命令。空查询只给「最近 5 条 + 命令」。
    let hits = Signal::derive(move || {
        let needle = query.get().trim().to_lowercase();
        let match_text = |text: &str| needle.is_empty() || text.to_lowercase().contains(&needle);
        let mut out: Vec<Hit> = Vec::new();
        if needle.is_empty() {
            out.extend(sessions.get().into_iter().take(5).map(|s| Hit::Session {
                title: session_title(&i18n, &s),
                id: s.id.clone(),
                workspace_id: (s.scope_kind == ConversationScopeKind::Workspace)
                    .then(|| s.workspace_id.clone())
                    .flatten(),
            }));
        } else {
            out.extend(
                projects
                    .get()
                    .into_iter()
                    .filter(|ws| match_text(&project_title(&i18n, ws)))
                    .take(8)
                    .map(|ws| Hit::Project { name: project_title(&i18n, &ws), id: ws.id.clone() }),
            );
            // 会话匹配域含所属项目名：搜项目名可见其下会话（副标题同一来源）。
            let project_index: std::collections::HashMap<String, String> = projects
                .get()
                .iter()
                .map(|ws| (ws.id.clone(), project_title(&i18n, ws)))
                .collect();
            out.extend(
                sessions
                    .get()
                    .into_iter()
                    .filter(|s| {
                        match_text(&session_title(&i18n, s))
                            || s.workspace_id
                                .as_ref()
                                .and_then(|wid| project_index.get(wid))
                                .is_some_and(|name| match_text(name))
                    })
                    .take(16)
                    .map(|s| Hit::Session {
                        title: session_title(&i18n, &s),
                        id: s.id.clone(),
                        workspace_id: (s.scope_kind == ConversationScopeKind::Workspace)
                            .then(|| s.workspace_id.clone())
                            .flatten(),
                    }),
            );
        }
        out.extend(
            commands()
                .into_iter()
                .filter(|hit| match_text(hit.label())),
        );
        out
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
                palette_error.set(None);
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
        let url = match &hit {
            Hit::Project { id, .. } => Some(format!("/chat/p/{id}?panel=sources")),
            Hit::Session { id, workspace_id, .. } => Some(match workspace_id {
                Some(ws) => format!("/chat/p/{ws}/{id}"),
                None => format!("/chat/{id}"),
            }),
            Hit::Command(command, _) => match command {
                Command::NewChat => Some("/chat".to_string()),
                Command::Settings => Some("/settings".to_string()),
                Command::Usage => Some("/usage".to_string()),
                Command::Shares => Some("/shares".to_string()),
                // 「新建项目」是先建后跳的动作，不是路由——异步执行。
                Command::NewProject => None,
            },
        };
        match url {
            Some(url) => {
                open.set(false);
                navigate(&url, NavigateOptions { scroll: false, ..Default::default() });
            }
            None => {
                let tok = token.get_untracked();
                if tok.is_empty() || busy.get_untracked() {
                    return;
                }
                busy.set(true);
                palette_error.set(None);
                let navigate = navigate.clone();
                leptos::task::spawn_local(async move {
                    let result = BrowserRestClient::new(&poc_api_base(), Some(tok))
                        .create_workspace("", "")
                        .await;
                    busy.set(false);
                    match result {
                        Ok(resp) => {
                            open.set(false);
                            navigate(
                                &format!("/chat/p/{}?panel=sources", resp.workspace.id),
                                Default::default(),
                            );
                        }
                        Err(err) => palette_error.set(Some(crate::errors::describe_transport(&err))),
                    }
                });
            }
        }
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

    // 组标题边界：项目数 / 会话数 / 命令头位置。
    let group_bounds = move || {
        hits.with(|list| {
            let projects = list.iter().filter(|h| matches!(h, Hit::Project { .. })).count();
            let sessions = list.iter().filter(|h| matches!(h, Hit::Session { .. })).count();
            let commands = list.len() - projects - sessions;
            (projects, sessions, commands)
        })
    };

    let project_name_of = move |workspace_id: &str| {
        projects
            .get()
            .into_iter()
            .find(|ws| ws.id == workspace_id)
            .map(|ws| project_title(&i18n, &ws))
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
            {move || palette_error.get().map(|err| view! {
                <p class="search-palette-error" role="alert" data-testid="search-palette-error">{err}</p>
            })}
            <ul class="search-palette-results" id="search-palette-results" role="listbox" data-testid="search-palette-results">
                {move || {
                    let list = hits.get();
                    if list.is_empty() {
                        return view! { <li class="search-palette-empty" data-testid="search-empty">{i18n.t("nav.noResults")}</li> }.into_any();
                    }
                    let (n_projects, n_sessions, _n_commands) = group_bounds();
                    let empty = query.get().trim().is_empty();
                    // 组标题：空查询 = 最近 + 命令；否则 项目/对话/命令。
                    let header_at = |idx: usize| -> Option<String> {
                        if empty {
                            if n_sessions > 0 && idx == 0 { return Some(i18n.t("nav.recentChats")); }
                            if idx == n_sessions { return Some(i18n.t("nav.commands")); }
                            return None;
                        }
                        if n_projects > 0 && idx == 0 { return Some(i18n.t("nav.projects")); }
                        if n_sessions > 0 && idx == n_projects { return Some(i18n.t("nav.chats")); }
                        if idx == n_projects + n_sessions { return Some(i18n.t("nav.commands")); }
                        None
                    };
                    list.into_iter()
                        .enumerate()
                        .map(|(idx, hit)| {
                            let group_header = header_at(idx);
                            let subtitle = match &hit {
                                Hit::Session { workspace_id: Some(ws), .. } => {
                                    project_name_of(ws)
                                }
                                _ => None,
                            };
                            let icon = match &hit {
                                Hit::Project { .. } => Some(Icon::Workspace),
                                Hit::Session { .. } => Some(Icon::Chat),
                                Hit::Command(..) => Some(Icon::ChevronRight),
                            };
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
                                    {icon.map(|kind| view! {
                                        <span class="search-palette-icon" aria-hidden="true">
                                            <IconView kind=kind size=14/>
                                        </span>
                                    })}
                                    <span class="search-palette-item-text">
                                        <span class="search-palette-item-label">{hit.label().to_string()}</span>
                                        {subtitle.map(|name| view! {
                                            <span class="search-palette-sub" data-testid="search-palette-sub">{name}</span>
                                        })}
                                    </span>
                                </li>
                            }
                        })
                        .collect_view()
                        .into_any()
                }}
            </ul>
            <div class="search-palette-footer" aria-hidden="true">
                {move || i18n.t("nav.paletteHints")}
            </div>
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
