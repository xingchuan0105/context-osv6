use crate::api_base::poc_api_base;
use crate::components::chat::{
    ChatCanvasModel, ChatComposer, ChatCopyButton, MessageActions, PreparedUserTurn,
};
use crate::components::icons::{Icon, IconView};
use crate::components::ui::{CosButton, CosButtonKind, CosButtonSize, CosIconButton};
use crate::components::project::{ProjectPanel, ProjectStore};
use crate::components::shell::{ContextTopBar, NavigationRail, NavigationState, SearchPalette};
use crate::components::ui::AppDialog;
use crate::i18n::use_i18n;
use crate::reducer::TurnStatus;
use crate::session::{ConversationMessage, MessageRole, messages_from_wire};
use contracts::workspaces::{ChatSession, Workspace};
use futures_util::StreamExt;
use leptos::prelude::*;
use leptos_router::NavigateOptions;
use leptos_router::hooks::{query_signal, use_location, use_navigate, use_params};
use leptos_router::params::Params;
use std::collections::HashSet;
use web_sdk::{
    BrowserHttpTransport, BrowserRestClient, Capability, ChatClient, CitationView,
    DisplayActivity, SourceCard, activities_for_display, capabilities_to_wire,
    progress_folded, mode_line, render_assistant_answer,
};

#[derive(Params, PartialEq, Clone, Debug)]
struct ChatParams {
    session_id: Option<String>,
    workspace_id: Option<String>,
}

#[derive(Clone, Copy)]
pub struct SharedChatModel(pub RwSignal<ChatCanvasModel>);

/// 待确认删除的会话上下文：项目内会话删除后回项目页，个人会话回 /chat。
#[derive(Clone)]
struct PendingDeleteSession {
    session_id: String,
    title: String,
    workspace_id: Option<String>,
}

/// Chat-first 页面：/chat 与 /chat/:session_id 共用。
/// 模型信号由 App 级上下文提供；路由参数只负责会话绑定，不重建模型。
#[component]
pub fn ChatPage(
    #[prop(optional)] knowledge_scope: Option<Signal<Vec<String>>>,
    #[prop(optional)] selected_scope: Option<Signal<Vec<String>>>,
    #[prop(optional)] share_source: Option<Signal<(String, String)>>,
    #[prop(optional)] share_challenge: Option<crate::components::share::turnstile::ShareChallenge>,
    /// 访客分享页：欢迎语主标题由宿主提供（如「向《库名》提问」），缺省回落 chat.heroTitle。
    #[prop(optional)] hero_title: Option<Signal<String>>,
    /// 外置输入框草稿：宿主可写入建议问题（分享页资料芯片点击填入）。
    #[prop(optional)] composer_draft: Option<RwSignal<String>>,
) -> impl IntoView {
    let is_shared = share_source.is_some();
    // 项目上下文把知识域挂到 ProjectStore；embedded（分享页/外部宿主）不挂。
    // Route 分支差异保证 /chat 与 /chat/p/* 间切换时整体 remount，
    // 因此 knowledge_chat 作为挂载期常量即可。
    let embedded = share_source.is_some() || knowledge_scope.is_some();
    let project_store = ProjectStore::new();
    let knowledge_scope = knowledge_scope.or((!embedded).then(|| project_store.knowledge_scope));
    let selected_scope = selected_scope.or((!embedded).then(|| project_store.selected_scope));
    let model = if is_shared { expect_context::<SharedChatModel>().0 } else { expect_context::<RwSignal<ChatCanvasModel>>() };
    if is_shared { on_cleanup(move || model.update(|m| { m.cancel(); })); }
    let token = expect_context::<RwSignal<String>>();
    let i18n = use_i18n();
    let params = use_params::<ChatParams>();
    let navigate = use_navigate();
    let location = use_location();
    let history_error = RwSignal::new(None::<String>);
    let history_loading = RwSignal::new(false);
    let history_load_gen = RwSignal::new(0_u64);
    let sessions_error = RwSignal::new(None::<String>);
    let sessions_loading = RwSignal::new(false);

    let composer = composer_draft.unwrap_or_else(|| RwSignal::new(String::new()));
    let transcript_ref = NodeRef::<leptos::html::Section>::new();
    let elapsed_secs = RwSignal::new(0_u32);
    let navigation = NavigationState::new();
    let follow_bottom = RwSignal::new(true);
    // 浮钮阈值独立于跟随闩：任一上滚即松闩（不打断阅读），
    // 离底超过一屏才出现「回到最新」。
    let far_from_bottom = RwSignal::new(false);
    let last_scroll_top = RwSignal::new(0_i32);
    let active_cite = RwSignal::new(None::<String>);
    provide_context(active_cite);
    provide_context(project_store);
    // None=自动（流式未出答案时展开，之后折叠）；Some 为用户显式选择。
    let progress_manual = RwSignal::new(None::<bool>);
    let files_blocked = RwSignal::new(false);
    let attachments = RwSignal::new(Vec::<contracts::chat::TurnAttachment>::new());
    let attachment_error = RwSignal::new(false);
    // 项目领域信号：rail 分区、搜索面板、右侧面板共用一份已加载列表。
    let workspaces = RwSignal::new(Vec::<Workspace>::new());
    let workspaces_loading = RwSignal::new(false);
    let workspaces_error = RwSignal::new(None::<String>);
    let workspaces_gen = RwSignal::new(0_u64);
    let palette_open = RwSignal::new(false);
    let projects_collapsed = persisted_flag("context-os.rail.projects.collapsed");
    let chats_collapsed = persisted_flag("context-os.rail.chats.collapsed");
    let expanded_projects = RwSignal::new(load_expanded_projects());
    let rename_project = RwSignal::new(None::<String>);
    let rename_project_value = RwSignal::new(String::new());
    let delete_project = RwSignal::new(None::<Workspace>);
    let rename_session = RwSignal::new(None::<String>);
    let rename_session_value = RwSignal::new(String::new());
    // 会话删除接口无恢复路径：先经应用内确认框，确认后再发请求。
    let delete_session_pending = RwSignal::new(None::<PendingDeleteSession>);
    // 删除失败错误留在确认框内呈现——遮罩之后的 rail 错误条对用户不可见。
    let delete_session_error = RwSignal::new(None::<String>);
    // 编辑并重发（IxD-2）：点「编辑」记录目标持久化消息并回填输入框；
    // 发送时先弹确认框，截断服务端历史后再走正常发送流。
    let pending_edit = RwSignal::new(None::<i64>);
    let edit_confirm = RwSignal::new(None::<i64>);
    let edit_busy = RwSignal::new(false);
    let edit_error = RwSignal::new(None::<String>);
    let rail_action_busy = RwSignal::new(false);
    let rail_action_error = RwSignal::new(None::<String>);
    let (panel_param, set_panel_param) = query_signal::<String>("panel");
    let ready_count = RwSignal::new(0_usize);
    let capabilities = RwSignal::new(Vec::<Capability>::new());
    let capabilities_manual = RwSignal::new(false);
    let last_scope = RwSignal::new(None::<Option<String>>);
    let (session_query, _) = query_signal::<String>("session");
    let route_workspace_id = Signal::derive(move || {
        if let Some(source) = share_source { return Some(source.get().1); }
        params
            .read()
            .as_ref()
            .ok()
            .and_then(|p| p.workspace_id.clone())
    });
    let route_session_id = Signal::derive(move || {
        if is_shared { return None; }
        let p_sid = params
            .read()
            .as_ref()
            .ok()
            .and_then(|p| p.session_id.clone());
        p_sid.or_else(|| session_query.get())
    });

    // 挂载期常量：/chat 与 /chat/p/* 是不同 route 分支，切换即 remount。
    let knowledge_chat = route_workspace_id.get_untracked().is_some() || embedded;

    // 空态上下文行（STYLE_BASELINE §8.3）：当前项目 · 就绪资料数 · 模式。
    // 顶栏已持有项目名，但空态需要在一屏内自证“正在用哪个项目、能检索什么”。
    let hero_project = Signal::derive(move || match route_workspace_id.get() {
        Some(wid) => {
            workspaces
                .get()
                .iter()
                .find(|w| w.id == wid)
                .map(|w| project_display(&i18n, w))
                .or_else(|| project_store.current.get().map(|w| project_display(&i18n, &w)))
                .unwrap_or_else(|| i18n.t("nav.untitledProject"))
        }
        None => i18n.t("chat.personalContext"),
    });
    let hero_has_scope = Signal::derive(move || knowledge_chat && ready_count.get() > 0);
    let hero_has_docs = Signal::derive(move || knowledge_chat && !project_store.documents.get().is_empty());
    let hero_scope = Signal::derive(move || {
        i18n.tf(
            "chat.heroScopeDocs",
            &[("count", &ready_count.get().to_string())],
        )
    });
    let hero_mode = Signal::derive(move || {
        i18n.t(if !knowledge_chat {
            if capabilities.get().contains(&Capability::Search) {
                "chat.personalSearch"
            } else {
                "chat.personalDirect"
            }
        } else if ready_count.get() == 0 {
            "chat.heroModeProjectEmpty"
        } else {
            mode_line(&capabilities.get(), true)
        })
    });
    // 示例问题只回填输入框，不自动发送：项目对话围绕资料，个人对话围绕表达与拆解。
    let hero_examples: &[&'static str] = if knowledge_chat {
        &["chat.exampleProject1", "chat.exampleProject2", "chat.exampleProject3"]
    } else {
        &["chat.examplePersonal1", "chat.examplePersonal2", "chat.examplePersonal3"]
    };

    // 引用 → 资料预览：doc 类引用打开 ?panel=sources&source= 深链，
    // 面板 Effect 负责按状态取正文/给提示。仅项目路由有此曲面。
    let open_source = Callback::new({
        let navigate = navigate.clone();
        let location = location.clone();
        move |doc_id: String| {
            if embedded || route_workspace_id.get_untracked().is_none() {
                return;
            }
            let path = location.pathname.get_untracked();
            navigate(
                &format!("{path}?panel=sources&source={doc_id}"),
                Default::default(),
            );
        }
    });
    provide_context(open_source);

    // 页面级标签：项目名 / 会话名 / 缺省对话标题，供 sr-only h1、
    // 文档标题与最近上下文记录共用。
    let page_label = Signal::derive(move || {
        match route_workspace_id.get() {
            Some(wid) => workspaces
                .get()
                .iter()
                .find(|w| w.id == wid)
                .map(|w| project_display(&i18n, w))
                .or_else(|| project_store.current.get().map(|w| project_display(&i18n, &w)))
                .unwrap_or_else(|| i18n.t("nav.untitledProject")),
            None => {
                let sid = route_session_id.get();
                model
                    .with(|m| {
                        m.manager()
                            .session_list
                            .iter()
                            .find(|s| Some(s.id.as_str()) == sid.as_deref())
                            .and_then(|s| s.title.clone())
                    })
                    .filter(|t| !t.is_empty())
                    .unwrap_or_else(|| i18n.t("chat.pageTitle"))
            }
        }
    });

    // 记录最近应用上下文 + 文档标题：深层页「← 回到」与设置回跳以此为锚。
    {
        let location = leptos_router::hooks::use_location();
        Effect::new(move |_| {
            let pathname = location.pathname.get();
            if embedded || !pathname.starts_with("/chat") {
                return;
            }
            let label = page_label.get();
            crate::components::shell::app_context::record_app_context(&pathname, &label);
            #[cfg(target_arch = "wasm32")]
            if let Some(document) = web_sys::window().and_then(|w| w.document()) {
                document.set_title(&format!("{label} · Context OS"));
            }
        });
    }
    // 只在「进入 Streaming」的跳变沿复位用户手动态。若直接跟随 model 信号，
    // 流式期间每个事件都会重跑此 Effect 把手动收起打回默认展开。
    let mut progress_was_streaming = false;
    Effect::new(move |_| {
        let streaming = model.with(|m| matches!(m.live_turn().status, TurnStatus::Streaming));
        if streaming && !progress_was_streaming {
            progress_manual.set(None);
        }
        progress_was_streaming = streaming;
    });

    // 附件超限提示随输入/附件删减实时清除；只清不置位——置位语义
    // 属于「发送尝试被拒」，非超限时不预提示。
    Effect::new(move |_| {
        let total = composer.get().len()
            + attachments
                .get()
                .iter()
                .map(|f| f.text.len() + f.filename.len())
                .sum::<usize>();
        if total <= contracts::chat::MAX_TURN_CONTEXT_BYTES {
            attachment_error.set(false);
        }
    });

    // 常驻秒表：发送时清零、流式期间每秒累计。不能挂在「status ==
    // Streaming」的 effect 上——每个 SSE 事件都重写 status，effect 反复
    // 触发会把计时器重置回 0（表现为计时一直在刷新而不是累计）。
    #[cfg(target_arch = "wasm32")]
    {
        if let Ok(handle) = set_interval_with_handle(
            move || {
                if model.with_untracked(|m| {
                    matches!(m.live_turn().status, TurnStatus::Streaming)
                }) {
                    elapsed_secs.update(|n| *n = n.saturating_add(1));
                }
            },
            std::time::Duration::from_secs(1),
        ) {
            on_cleanup(move || handle.clear());
        }
    }

    Effect::new(move |_| {
        let _chars = model.with(|m| m.live_turn().answer_text.len());
        let _n = model.with(|m| m.manager().active.messages.len());
        if follow_bottom.get() {
            scroll_transcript_to_bottom();
        }
    });

    // 流式答案渲染节流：Token 事件粒度下每事件全量 markdown→inner_html
    // 重建成本过高、帧率被拖慢——合并到 ≥90ms 一次渲染；非流式/终态
    // 立即渲染，保证 Done 落定无残帧。
    let live_render = RwSignal::new(web_sdk::RenderedAnswer {
        html: String::new(),
        cards: Vec::new(),
    });
    #[cfg(target_arch = "wasm32")]
    let last_paint = RwSignal::new(0.0f64);
    #[cfg(target_arch = "wasm32")]
    let trailing: RwSignal<Option<TimeoutHandle>> = RwSignal::new(None);
    Effect::new(move |_| {
        let _len = model.with(|m| m.live_turn().answer_text.len());
        let _citations = model.with(|m| m.live_turn().citations.len());
        let status = model.with(|m| m.live_turn().status.clone());
        #[cfg(target_arch = "wasm32")]
        {
            if !matches!(status, TurnStatus::Streaming) {
                trailing.update(|t| {
                    if let Some(h) = t.take() {
                        h.clear();
                    }
                });
                paint_live_render(model, live_render, last_paint);
            } else if js_sys::Date::now() - last_paint.get_untracked() >= 90.0 {
                paint_live_render(model, live_render, last_paint);
            } else if trailing.get_untracked().is_none() {
                if let Ok(handle) = set_timeout_with_handle(
                    move || {
                        trailing.set(None);
                        paint_live_render(model, live_render, last_paint);
                    },
                    std::time::Duration::from_millis(90),
                ) {
                    trailing.set(Some(handle));
                }
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = status;
            let rendered = model.with(|m| {
                render_message_answer(&m.live_turn().answer_text, &m.live_turn().citations)
            });
            live_render.set(rendered);
        }
    });

    // 路由参数 → 会话绑定（仅客户端 Effect 执行）。
    // 与 Next use-chat-session 同规则：参数等于当前流刚确立的 session id 时
    // 是 URL 落地的回显，不得再次切换打断流。
    // 注意：模型读取必须 untracked —— Effect 只应响应路由参数变化。若订阅了
    // model，新流确立 session id 的瞬间（URL 尚未更新）会误判成"切换到旧会话"，
    // 清空消息并作废当前流。
    Effect::new(move |_| {
        let ws_id = route_workspace_id.get();
        if let Some(source) = share_source {
            let (_, workspace_id) = source.get();
            model.update(|m| m.switch_to_workspace(&workspace_id, None));
            return;
        }
        let session_id = route_session_id.get();
        if let Some(ws_id) = ws_id {
            let needs_bind = model.with_untracked(|m| {
                m.manager().active.workspace_id.as_deref() != Some(ws_id.as_str())
                    || m.manager().active.session_id != session_id
            });
            if needs_bind {
                model.update(|m| {
                    if let Some(sid) = &session_id {
                        if let Some(session) = m
                            .manager()
                            .session_list
                            .iter()
                            .find(|session| session.id == *sid)
                            .cloned()
                        {
                            m.switch_to_session(&session);
                            return;
                        }
                    }
                    m.switch_to_workspace(&ws_id, session_id.as_deref());
                });
            }
        } else if let Some(session_id) = &session_id {
            let needs_bind = model.with_untracked(|m| {
                m.manager().active.session_id.as_deref() != Some(session_id.as_str())
                    || m.manager().active.workspace_id.is_some()
            });
            if needs_bind {
                model.update(|m| {
                    if let Some(session) = m
                        .manager()
                        .session_list
                        .iter()
                        .find(|session| session.id == *session_id)
                        .cloned()
                    {
                        m.switch_to_session(&session);
                    } else {
                        m.switch_to_personal_session(session_id);
                    }
                });
            }
        } else {
            let should_reset = model.with_untracked(|m| {
                m.manager().active.workspace_id.is_some()
                    || (!m.is_streaming() && m.manager().active.session_id.is_some())
            });
            if should_reset {
                model.update(|m| m.new_personal_chat(None));
                history_error.set(None);
                history_loading.set(false);
                history_load_gen.update(|n| *n += 1);
            }
        }

        if let Some(session_id) = session_id {
            let token_value = token.get_untracked();
            let should_load = !token_value.is_empty()
                && model.with_untracked(|m| {
                    !m.is_streaming()
                        && m.manager().active.messages.is_empty()
                        && m.manager().active.session_id.as_deref() == Some(session_id.as_str())
                });
            if should_load {
                let epoch = model.with_untracked(|m| m.manager().conversation_epoch);
                spawn_load_history(
                    model,
                    session_id,
                    epoch,
                    token_value,
                    history_error,
                    history_loading,
                    history_load_gen,
                );
            }
        }
    });

    Effect::new(move |_| {
        let token_value = token.get();
        if is_shared { return; }
        if token_value.is_empty() {
            model.update(|m| m.replace_session_list(Vec::new()));
            return;
        }
        spawn_refresh_sessions(
            model,
            Some(token_value.clone()),
            Some((sessions_error, sessions_loading)),
            Some(workspaces_gen),
        );
        let session_id = route_session_id.get_untracked();
        let Some(session_id) = session_id else {
            return;
        };
        let should_load = model.with_untracked(|m| {
            !m.is_streaming()
                && m.manager().active.messages.is_empty()
                && m.manager().active.session_id.as_deref() == Some(session_id.as_str())
        });
        if should_load {
            let epoch = model.with_untracked(|m| m.manager().conversation_epoch);
            spawn_load_history(
                model,
                session_id,
                epoch,
                token_value,
                history_error,
                history_loading,
                history_load_gen,
            );
        }
    });

    // 当前路由项目自动展开：经深链/会话跳转进入项目时，嵌套列表不应停留在折叠态。
    Effect::new(move |_| {
        if let Some(wid) = route_workspace_id.get() {
            expanded_projects.update(|set| {
                if set.insert(wid) {
                    persist_expanded(set);
                }
            });
        }
    });

    // 项目列表：与会话同源的已加载数据，供 rail 分区与搜索面板共用。
    Effect::new(move |_| {
        if is_shared { return; }
        let tok = token.get();
        let generation = workspaces_gen.get();
        if tok.is_empty() {
            workspaces.set(Vec::new());
            workspaces_loading.set(false);
            workspaces_error.set(None);
            return;
        }
        workspaces_loading.set(true);
        workspaces_error.set(None);
        leptos::task::spawn_local(async move {
            let result = BrowserRestClient::new(&poc_api_base(), Some(tok.clone()))
                .list_workspaces()
                .await;
            if token.try_get_untracked().as_deref() != Some(tok.as_str())
                || workspaces_gen.try_get_untracked() != Some(generation)
            {
                return;
            }
            match result {
                Ok(list) => workspaces.set(list.workspaces),
                Err(err) => workspaces_error.set(Some(crate::errors::describe_transport(&err))),
            }
            workspaces_loading.set(false);
        });
    });

    // 右侧面板 URL 同步：?panel=sources|notes 是唯一开关事实源，
    // 深链/项目行点击/顶栏切换都经它，SidePanel 本地关闭则清 query。
    Effect::new(move |_| {
        // 公开分享页不参与项目面板同步：?panel 不得写入 /shared/*，也不自动展开私有面板。
        let in_workspace = !embedded && route_workspace_id.get().is_some();
        match panel_param.get().as_deref() {
            Some("notes") => {
                project_store.active_tab.set("notes");
                project_store.panel_open.set(true);
            }
            Some("closed") => project_store.panel_open.set(false),
            Some(_) => {
                project_store.active_tab.set("sources");
                project_store.panel_open.set(true);
            }
            // 项目上下文在宽屏停靠模式下默认展开资料栏；窄屏抽屉与个人聊天不展开。
            None => project_store.panel_open.set(in_workspace && !crate::narrow_viewport()),
        }
    });
    Effect::new(move |_| {
        // 面板内 tab 切换回写 ?panel= 保持深链一致。
        if project_store.panel_open.get()
            && !embedded
            && route_workspace_id.get().is_some()
            && panel_param.get_untracked().as_deref() != Some(project_store.active_tab.get())
        {
            set_panel_param.set(Some(project_store.active_tab.get().to_string()));
        }
    });

    // A workspace session opened through an old /chat URL belongs in its workspace.
    let navigate_workspace_session = navigate.clone();
    Effect::new(move |_| {
        if knowledge_chat { return; }
        let Some(requested) = route_session_id.get() else { return; };
        let destination = model.with(|m| {
            let active = &m.manager().active;
            (active.session_id.as_deref() == Some(requested.as_str()))
                .then(|| active.workspace_id.clone()).flatten()
        });
        if let Some(workspace) = destination {
            navigate_workspace_session(&format!("/chat/p/{workspace}/{requested}"), NavigateOptions { replace: true, scroll: false, ..Default::default() });
        }
    });

    let current_token = move || {
        let value = token.get_untracked();
        (!value.is_empty()).then_some(value)
    };

    Effect::new(move |_| {
        let next = params
            .read()
            .as_ref()
            .ok()
            .and_then(|p| p.session_id.clone());
        let prev = last_scope.get_untracked();
        if prev.as_ref() == Some(&next) {
            return;
        }
        if let Some(prev_sid) = prev {
            let landing_from_new = prev_sid.is_none() && next.is_some();
            if !landing_from_new {
                capabilities.set(Vec::new());
                capabilities_manual.set(false);
                ready_count.set(0);
            }
        }
        last_scope.set(Some(next));
    });

    Effect::new(move |_| {
        let ready = knowledge_scope.map(|scope| scope.get().len()).unwrap_or(0);
        let _ = model.with(|m| m.manager().conversation_epoch);
        ready_count.set(ready);
        let manual = capabilities_manual.get_untracked();
        let current = capabilities.get_untracked();
        let mut next = current.clone();
        if !knowledge_chat || ready == 0 {
            next.retain(|cap| *cap != Capability::Rag);
        } else if !manual && !next.contains(&Capability::Rag) {
            next.insert(0, Capability::Rag);
        }
        if next != current {
            capabilities.set(next);
        }
    });

    let try_prepare_turn = move |query: &str| {
        let query = query.trim().to_string();
        if query.is_empty() || history_loading.get_untracked() || files_blocked.get_untracked()
            || share_challenge.is_some_and(|challenge| challenge.blocked_untracked()) {
            return None;
        }
        let caps = capabilities_to_wire(&capabilities.get_untracked());
        let files = attachments.get_untracked();
        if !files.is_empty() && query.len() + files.iter().map(|f| f.text.len() + f.filename.len()).sum::<usize>() > contracts::chat::MAX_TURN_CONTEXT_BYTES {
            attachment_error.set(true);
            return None;
        }
        attachment_error.set(false);
        let mut model = model.write();
        if model.is_streaming() {
            None
        } else {
            let mut turn = model.prepare_user_turn_with_attachments(&query, &caps, files);
            turn.request.doc_scope = selected_scope.map(|scope| scope.get_untracked()).unwrap_or_default();
            if let Some(source) = share_source {
                turn.request.source_type = Some("share".into());
                turn.request.source_token = Some(source.get_untracked().0);
                turn.request.turnstile_token = share_challenge.and_then(|challenge| challenge.consume());
                turn.request.messages = model.manager().active.messages.iter().rev().skip(1).rev().map(|message| contracts::chat::ChatTurnInput {
                    role: if message.role == MessageRole::User { "user" } else { "assistant" }.into(),
                    content: message.content.clone(), resolved_query: None,
                }).collect();
            }
            Some(turn)
        }
    };

    // perform_send 与 send 分离：send 先拦截「编辑并重发」挂起态，
    // 确认截断成功后回调 perform_send 走统一发送流。
    let perform_send = Callback::new({
        let navigate = navigate.clone();
        move |_: ()| {
            let Some(turn) = try_prepare_turn(&composer.get()) else {
                return;
            };
            composer.set(String::new());
            attachments.set(Vec::new());
            follow_bottom.set(true);
            spawn_chat_stream(model, turn, current_token(), navigate.clone(), Some(workspaces_gen), elapsed_secs);
        }
    });

    let send = move |()| {
        if let Some(mid) = pending_edit.get_untracked() {
            edit_confirm.set(Some(mid));
            return;
        }
        perform_send.run(());
    };

    let stop = move |_| {
        model.update(|m| {
            m.cancel();
        });
    };

    let retry = {
        let navigate = navigate.clone();
        move |_| {
            if history_loading.get_untracked() || files_blocked.get_untracked()
                || share_challenge.is_some_and(|challenge| challenge.blocked_untracked()) {
                return;
            }
            let caps = capabilities_to_wire(&capabilities.get_untracked());
            let turn = model.write().retry_last_with(&caps);
            if let Some(mut turn) = turn {
                turn.request.doc_scope = selected_scope.map(|scope| scope.get_untracked()).unwrap_or_default();
                if let Some(source) = share_source {
                    turn.request.source_type = Some("share".into());
                    turn.request.source_token = Some(source.get_untracked().0);
                    turn.request.turnstile_token = share_challenge.and_then(|challenge| challenge.consume());
                    turn.request.messages = model.with_untracked(|m| m.manager().active.messages.iter().rev().skip(1).rev().map(|message| contracts::chat::ChatTurnInput {
                        role: if message.role == MessageRole::User { "user" } else { "assistant" }.into(),
                        content: message.content.clone(), resolved_query: None,
                    }).collect());
                }
                follow_bottom.set(true);
                spawn_chat_stream(model, turn, current_token(), navigate.clone(), Some(workspaces_gen), elapsed_secs);
            }
        }
    };
    // Callback 是 Copy；下面 Show 的 fallback 是 Fn 闭包，不能 move 非 Copy 捕获。
    let send_cb = Callback::new(send);
    let stop_cb = Callback::new(stop);
    let retry_cb = Callback::new(retry);
    // 「继续检索」：绕过 composer 直发续接语义 query，不覆盖用户已输入内容。
    // 后端以上一 assistant turn_metadata 的 resume_state 恢复文档范围与游标。
    let resume_cb = Callback::new({
        let navigate = navigate.clone();
        move |_| {
            let Some(turn) = try_prepare_turn(&i18n.t("chat.resumeQuery")) else {
                return;
            };
            follow_bottom.set(true);
            spawn_chat_stream(model, turn, current_token(), navigate.clone(), Some(workspaces_gen), elapsed_secs);
        }
    });
    // 消息级"重新生成"只出现在最后一条助手消息上，复用 retry 链路。
    let last_assistant_id = Signal::derive(move || {
        model.with(|m| {
            m.manager()
                .active
                .messages
                .iter()
                .rev()
                .find(|message| message.role == MessageRole::Assistant)
                .map(|message| message.id.clone())
        })
    });
    // 全局「新对话」回 /chat（IA wayfinding）：项目上下文由 rail 项目名
    // 进入（/chat/p/{ws} 本身即该项目的新对话页），按钮不做上下文归属——
    // 否则在项目页内点击是同 URL 导航，对用户呈无反馈死按钮。
    let start_new = {
        let navigate = navigate.clone();
        move |_| {
            navigation.open.set(false);
            model.update(|m| m.new_personal_chat(None));
            capabilities.set(Vec::new());
            capabilities_manual.set(false);
            ready_count.set(0);
            history_error.set(None);
            history_loading.set(false);
            history_load_gen.update(|n| *n += 1);
            navigate(
                "/chat",
                NavigateOptions {
                    scroll: false,
                    ..Default::default()
                },
            );
        }
    };

    let open_session = {
        let navigate = navigate.clone();
        move |session: ChatSession| {
            if model.with(|m| m.is_streaming()) {
                return;
            }
            navigation.open.set(false);
            if session.scope_kind == contracts::workspaces::ConversationScopeKind::Workspace {
                if let Some(ws_id) = &session.workspace_id {
                    // 面板开着时带 ?panel 续上，关闭态不带参数。
                    let panel = panel_param.get_untracked().unwrap_or_default();
                    let suffix = if panel.is_empty() { String::new() } else { format!("?panel={panel}") };
                    navigate(
                        &format!("/chat/p/{}/{}{}", ws_id, session.id, suffix),
                        NavigateOptions {
                            scroll: false,
                            ..Default::default()
                        },
                    );
                    return;
                }
            }
            navigate(
                &format!("/chat/{}", session.id),
                NavigateOptions {
                    scroll: false,
                    ..Default::default()
                },
            );
        }
    };

    let is_streaming = move || model.with(|m| m.is_streaming());
    let composer_locked = move || is_streaming() || history_loading.get() || files_blocked.get()
        || share_challenge.is_some_and(|challenge| challenge.blocked());
    let attach_disabled = Signal::derive(move || {
        token.get().is_empty() || is_streaming() || history_loading.get()
    });
    let can_retry = Signal::derive(move || {
        model.with(|m| {
            !m.is_streaming()
                && m.has_retry_context()
                && !history_loading.get()
                && !files_blocked.get()
                && !share_challenge.is_some_and(|challenge| challenge.blocked())
                && m.manager()
                    .active
                    .messages
                    .iter()
                    .any(|message| message.role == MessageRole::User)
        })
    });
    // 取消/失败占住重试位：此时隐藏消息级 regen，保证「重新生成」全页唯一。
    let live_needs_retry = Signal::derive(move || {
        model.with(|m| matches!(
            m.live_turn().status,
            TurnStatus::Cancelled | TurnStatus::Error { .. }
        ))
    });
    // 编辑入口仅对已持久化消息开放；流式/历史加载/embedded 页内禁用——
    // embedded 不挂载确认对话框（与下方 !embedded 分支同域），且
    // 截断与在途 append 无互斥，竞态期间先禁入口（残留竞态见端口注释）。
    let can_edit = Signal::derive(move || {
        !embedded && !is_streaming() && !history_loading.get()
    });
    // 会话切换即放弃未发送的编辑意图（目标消息属于旧会话）。
    Effect::new(move |_| {
        let _ = model.with(|m| m.manager().conversation_epoch);
        pending_edit.set(None);
    });

    // 会话行：个人区与项目嵌套区共用。pin 直接翻转；rename/delete 走对话框；
    // 删除当前会话时导航回容器页。
    let session_row: Callback<ChatSession, AnyView> = Callback::new(move |session: ChatSession| {
        let sid = session.id.clone();
        let current_sid = sid.clone();
        let current_sid2 = sid.clone();
        let sid_pin = sid.clone();
        let sid_rename = sid.clone();
        let sid_delete = sid.clone();
        let ws_of_session = session.workspace_id.clone();
        let session_for_open = session.clone();
        let title = session
            .title
            .as_deref()
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| i18n.t("chat.untitled"));
        let title_for_delete = title.clone();
        let pinned = session.pinned;
        view! {
            <li class="rail-session-item" data-testid="session-item" data-session-id=sid.clone()>
                <button
                    type="button"
                    class="rail-session-open chat-session-item"
                    data-testid="open-session"
                    aria-current=move || {
                        model.with(|m| m.manager().active.session_id.as_deref() == Some(current_sid.as_str()))
                            .then_some("page")
                    }
                    data-current=move || {
                        model.with(|m| m.manager().active.session_id.as_deref() == Some(current_sid2.as_str()))
                            .to_string()
                    }
                    disabled=move || is_streaming()
                    on:click={
                        let open_session = open_session.clone();
                        move |_| open_session(session_for_open.clone())
                    }
                >
                    {pinned.then(|| view! { <IconView kind=Icon::Pin size=12 class="rail-session-pin"/> })}
                    <span class="rail-session-title">{title.clone()}</span>
                </button>
                <span class="cos-row-actions">
                    <CosIconButton icon=Icon::Pin size=CosButtonSize::Sm test_id="pin-session" aria_label=move || i18n.t(if pinned { "workspaceUnpinSessionAction" } else { "workspacePinSessionAction" }) disabled=move || rail_action_busy.get() on_click=Callback::new(move |_| {
                            let tok = token.get_untracked();
                            if tok.is_empty() || rail_action_busy.get_untracked() { return; }
                            rail_action_busy.set(true);
                            rail_action_error.set(None);
                            let sid = sid_pin.clone();
                            leptos::task::spawn_local(async move {
                                let result = BrowserRestClient::new(&poc_api_base(), Some(tok.clone()))
                                    .update_session(&sid, None, Some(!pinned))
                                    .await;
                                rail_action_busy.set(false);
                                match result {
                                    Ok(_) => spawn_refresh_sessions(model, Some(tok), None, Some(workspaces_gen)),
                                    Err(err) => rail_action_error.set(Some(crate::errors::describe_transport(&err))),
                                }
                            });
                        })/>
                    <CosIconButton icon=Icon::Pencil size=CosButtonSize::Sm test_id="rename-session" aria_label=move || i18n.t("nav.renameSession") disabled=move || rail_action_busy.get() on_click=Callback::new(move |_| {
                            rename_session_value.set(title.clone());
                            rename_session.set(Some(sid_rename.clone()));
                        })/>
                    <CosIconButton icon=Icon::Trash kind=CosButtonKind::Danger size=CosButtonSize::Sm test_id="delete-session" aria_label=move || i18n.t("dashboardActionDelete") disabled=move || rail_action_busy.get() on_click=Callback::new(move |_| {
                            delete_session_error.set(None);
                            delete_session_pending.set(Some(PendingDeleteSession {
                                session_id: sid_delete.clone(),
                                title: title_for_delete.clone(),
                                workspace_id: ws_of_session.clone(),
                            }));
                        })/>
                </span>
            </li>
        }
        .into_any()
    });

    // embedded（分享页/外部宿主）不挂应用壳；项目上下文是独立壳，照常显示。
    let show_app_bar = Signal::derive(move || !embedded);
    // D7：个人聊天页不渲染顶栏；仅项目会话页显示上下文栏（项目名/分享/面板开关）。
    let show_top_bar = Signal::derive(move || !embedded && route_workspace_id.get().is_some());

    let open_search = Callback::new(move |_| palette_open.set(true));

    view! {
        <div class=move || if show_app_bar.get() { "app-layout" } else { "chat-embed" }
            data-navigation-open=move || navigation.open.get().to_string()
            data-navigation-collapsed=move || navigation.collapsed.get().to_string()>
        <div class="chat-shell">
            {let navigate = navigate.clone(); (!embedded).then(move || view! {
            <NavigationRail state=navigation on_search=open_search>
                <CosButton icon=Icon::Plus block=true test_id="new-chat-button" on_click=Callback::new(start_new)>
                    {move || i18n.t("chat.newConversation")}
                </CosButton>
                {move || rail_action_error.get().map(|message| {
                    view! { <p role="alert" class="chat-error" data-testid="rail-action-error">{message}</p> }
                })}

                // ── 项目分区（知识库容器，项目会话嵌套其下） ──
                <section class="rail-nav-section" data-testid="rail-projects-section">
                    <div class="rail-nav-head">
                        <button
                            type="button"
                            class="rail-nav-toggle"
                            aria-expanded=move || (!projects_collapsed.get()).to_string()
                            aria-controls="rail-projects-list"
                            data-testid="projects-section-toggle"
                            on:click=move |_| {
                                projects_collapsed.update(|v| *v = !*v);
                                persist_flag("context-os.rail.projects.collapsed", projects_collapsed.get_untracked());
                            }
                        >
                            {move || view! { <IconView kind=if projects_collapsed.get() { Icon::ChevronRight } else { Icon::ChevronDown } size=12/> }}
                            <span>{move || i18n.t("nav.projects")}</span>
                        </button>
                        <CosIconButton icon=Icon::Plus size=CosButtonSize::Sm test_id="new-project-button" aria_label=move || i18n.t("nav.newProject") title=move || i18n.t("nav.newProject") disabled=move || rail_action_busy.get() on_click=Callback::new({
                                let navigate = navigate.clone();
                                move |_| {
                                let tok = token.get_untracked();
                                if tok.is_empty() || rail_action_busy.get_untracked() { return; }
                                rail_action_busy.set(true);
                                rail_action_error.set(None);
                                let navigate = navigate.clone();
                                leptos::task::spawn_local(async move {
                                    let result = BrowserRestClient::new(&poc_api_base(), Some(tok))
                                        .create_workspace("", "")
                                        .await;
                                    rail_action_busy.set(false);
                                    match result {
                                        Ok(resp) => {
                                            workspaces_gen.update(|n| *n += 1);
                                            navigate(
                                                &format!("/chat/p/{}?panel=sources", resp.workspace.id),
                                                NavigateOptions { scroll: false, ..Default::default() },
                                            );
                                        }
                                        Err(err) => rail_action_error.set(Some(crate::errors::describe_transport(&err))),
                                    }
                                });
                                }
                            })/>
                    </div>
                    <div id="rail-projects-list" hidden=move || projects_collapsed.get()>
                        <Show when=move || workspaces_loading.get()>
                            <p class="chat-sessions-hint" data-testid="projects-loading">{move || i18n.t("common.loading")}</p>
                        </Show>
                        {move || workspaces_error.get().map(|message| view! {
                            <div class="chat-session-error" data-testid="projects-error">
                                <p class="chat-error" role="alert">{message}</p>
                                <CosButton size=CosButtonSize::Sm test_id="projects-retry" on_click=Callback::new(move |_| workspaces_gen.update(|n| *n += 1))>
                                    {move || i18n.t("chat.retry")}
                                </CosButton>
                            </div>
                        })}
                        <Show when=move || {
                            !token.with(|v| v.is_empty())
                                && !workspaces_loading.get()
                                && workspaces_error.get().is_none()
                                && workspaces.get().is_empty()
                        }>
                            <p class="chat-sessions-hint" data-testid="projects-empty">{move || i18n.t("nav.projectsEmpty")}</p>
                        </Show>
                        <ul class="rail-project-items">
                            <For
                                each=move || workspaces.get()
                                key=|ws| (ws.id.clone(), ws.name.clone(), ws.title.clone())
                                children=move |ws| {
                                    let pid = ws.id.clone();
                                    let name = project_display(&i18n, &ws);
                                    let pid_current = pid.clone();
                                    let pid_expanded = pid.clone();
                                    let pid_ctl = pid.clone();
                                    let pid_icon = pid.clone();
                                    let pid_nav = pid.clone();
                                    let pid_list = pid.clone();
                                    let pid_hidden = pid.clone();
                                    let pid_each = pid.clone();
                                    let pid_share = pid.clone();
                                    let pid_rename = pid.clone();
                                    let name_rename = name.clone();
                                    let ws_for_delete = ws.clone();
                                    view! {
                                        <li class="rail-project" data-testid="project-item" data-project-id=pid.clone()>
                                            <div class="rail-project-row" data-current=move || {
                                                (route_workspace_id.get().as_deref() == Some(pid_current.as_str())).to_string()
                                            }>
                                                <CosIconButton
                                                    icon=move || if expanded_projects.get().contains(&pid_icon) { Icon::ChevronDown } else { Icon::ChevronRight }
                                                    size=CosButtonSize::Sm
                                                    aria_expanded=Signal::derive(move || expanded_projects.get().contains(&pid_expanded))
                                                    aria_controls=format!("rail-project-sessions-{pid_ctl}")
                                                    aria_label=move || i18n.t("nav.expandProject")
                                                    test_id="project-expand"
                                                    on_click=Callback::new({
                                                        let pid_toggle = pid.clone();
                                                        move |_| {
                                                            expanded_projects.update(|set| {
                                                                if !set.insert(pid_toggle.clone()) { set.remove(&pid_toggle); }
                                                            });
                                                            persist_expanded(&expanded_projects.get_untracked());
                                                        }
                                                    })
                                                />
                                                <button
                                                    type="button"
                                                    class="rail-project-name"
                                                    data-testid="project-open"
                                                    on:click={
                                                        let navigate = navigate.clone();
                                                        let pid_nav = pid_nav.clone();
                                                        move |_| {
                                                            navigation.open.set(false);
                                                            expanded_projects.update(|set| { set.insert(pid_nav.clone()); });
                                                            persist_expanded(&expanded_projects.get_untracked());
                                                            navigate(
                                                                &format!("/chat/p/{pid_nav}?panel=sources"),
                                                                NavigateOptions { scroll: false, ..Default::default() },
                                                            );
                                                        }
                                                    }
                                                >
                                                    {name}
                                                </button>
                                                <span class="cos-row-actions">
                                                    <CosIconButton icon=Icon::External size=CosButtonSize::Sm href=format!("/dashboard/{pid_share}/share") aria_label=move || i18n.t("navigation.share") title=move || i18n.t("navigation.share") test_id="share-project"/>
                                                        <CosIconButton icon=Icon::Pencil size=CosButtonSize::Sm test_id="rename-project" aria_label=move || i18n.t("nav.renameProject") disabled=move || rail_action_busy.get() on_click=Callback::new(move |_| {
                                                            rename_project_value.set(name_rename.clone());
                                                            rename_project.set(Some(pid_rename.clone()));
                                                        })/>
                                                    <CosIconButton icon=Icon::Trash size=CosButtonSize::Sm kind=CosButtonKind::Danger test_id="delete-project" aria_label=move || i18n.t("nav.deleteProject") disabled=move || rail_action_busy.get() on_click=Callback::new(move |_| delete_project.set(Some(ws_for_delete.clone())))/>
                                                </span>
                                            </div>
                                            <ul
                                                class="rail-project-sessions"
                                                id=format!("rail-project-sessions-{pid_list}")
                                                hidden=move || !expanded_projects.get().contains(&pid_hidden)
                                            >
                                                <For
                                                    each=move || model.with(|m| {
                                                        m.manager().session_list.iter()
                                                            .filter(|s| s.workspace_id.as_deref() == Some(pid_each.as_str()))
                                                            .cloned()
                                                            .collect::<Vec<_>>()
                                                    })
                                                    key=|session| (session.id.clone(), session.pinned, session.title.clone())
                                                    children=move |session| session_row.run(session)
                                                />
                                            </ul>
                                        </li>
                                    }
                                }
                            />
                        </ul>
                    </div>
                </section>

                // ── 聊天分区（个人会话，workspace_id 为空） ──
                <section class="rail-nav-section" data-testid="rail-chats-section">
                    <div class="rail-nav-head">
                        <button
                            type="button"
                            class="rail-nav-toggle"
                            aria-expanded=move || (!chats_collapsed.get()).to_string()
                            aria-controls="rail-chats-list"
                            data-testid="chats-section-toggle"
                            on:click=move |_| {
                                chats_collapsed.update(|v| *v = !*v);
                                persist_flag("context-os.rail.chats.collapsed", chats_collapsed.get_untracked());
                            }
                        >
                            {move || view! { <IconView kind=if chats_collapsed.get() { Icon::ChevronRight } else { Icon::ChevronDown } size=12/> }}
                            <span>{move || i18n.t("nav.chats")}</span>
                        </button>
                    </div>
                    <div id="rail-chats-list" hidden=move || chats_collapsed.get()>
                        <Show when=move || token.with(|value| value.is_empty())>
                            <p class="chat-sessions-hint" data-testid="session-auth-hint">{move || i18n.t("chat.signInToLoadSessions")}</p>
                        </Show>
                        <Show when=move || sessions_loading.get()>
                            <p class="chat-sessions-hint" data-testid="session-loading">{move || i18n.t("chat.sessionsLoading")}</p>
                        </Show>
                        <Show when=move || {
                            !token.with(|value| value.is_empty())
                                && !sessions_loading.get()
                                && sessions_error.get().is_none()
                                && model.with(|m| m.manager().session_list.iter().all(|s| s.workspace_id.is_some()))
                        }>
                            <p class="chat-sessions-hint" data-testid="session-empty">{move || i18n.t("chat.noSessions")}</p>
                        </Show>
                        {move || {
                            sessions_error.get().map(|message| {
                                view! {
                                    <div class="chat-session-error" data-testid="session-list-error">
                                        <p class="chat-error" role="alert">{message}</p>
                                        <CosButton size=CosButtonSize::Sm test_id="session-retry" on_click=Callback::new(move |_| {
                                                spawn_refresh_sessions(
                                                    model,
                                                    current_token(),
                                                    Some((sessions_error, sessions_loading)),
                                                    Some(workspaces_gen),
                                                );
                                            })>
                                            {move || i18n.t("chat.retry")}
                                        </CosButton>
                                    </div>
                                }
                            })
                        }}
                        <ul class="chat-session-items">
                            <For
                                each=move || model.with(|m| {
                                    m.manager().session_list.iter()
                                        .filter(|s| s.workspace_id.is_none())
                                        .cloned()
                                        .collect::<Vec<_>>()
                                })
                                key=|session| (session.id.clone(), session.pinned, session.title.clone())
                                children=move |session| session_row.run(session)
                            />
                        </ul>
                    </div>
                </section>
                {move || {
                    history_error.get().map(|message| {
                        view! {
                            <div class="chat-session-error" data-testid="session-error">
                                <p class="chat-error" role="alert">{message}</p>
                                <CosButton size=CosButtonSize::Sm test_id="history-retry" on_click=Callback::new(move |_| {
                                        let Some(session_id) = route_session_id.get_untracked() else {
                                            return;
                                        };
                                        let token_value = token.get_untracked();
                                        if token_value.is_empty() {
                                            return;
                                        }
                                        let epoch = model.with_untracked(|m| {
                                            m.manager().conversation_epoch
                                        });
                                        spawn_load_history(
                                            model,
                                            session_id,
                                            epoch,
                                            token_value,
                                            history_error,
                                            history_loading,
                                            history_load_gen,
                                        );
                                    })>
                                    {move || i18n.t("chat.retry")}
                                </CosButton>
                            </div>
                        }
                    })
                }}
            </NavigationRail>
            })}
            <div class="app-layout-main" inert=move || navigation.open.get()>
            <Show when=move || !embedded && route_workspace_id.get().is_none()>
                <CosIconButton icon=Icon::Sidebar size=CosButtonSize::Lg
                    class="chat-rail-fab" id="navigation-toggle-fab" test_id="chat-rail-fab"
                    aria_controls="chat-session-drawer" aria_expanded=Signal::derive(move || navigation.open.get())
                    aria_label=move || i18n.t("chat.sessionsToggle")
                    on_click=Callback::new(move |_| navigation.toggle())/>
            </Show>
            <Show when=move || show_top_bar.get()>
                <ContextTopBar state=navigation title=Signal::derive(move || {
                    match route_workspace_id.get() {
                        Some(wid) => workspaces
                            .get()
                            .iter()
                            .find(|w| w.id == wid)
                            .map(|w| project_display(&i18n, w))
                            .or_else(|| project_store.current.get().map(|w| project_display(&i18n, &w)))
                            .unwrap_or_else(|| i18n.t("nav.untitledProject")),
                        None => i18n.t("chat.pageTitle"),
                    }
                })>
                    {move || route_workspace_id.get().map(|wid| {
                        let share_href = format!("/dashboard/{wid}/share");
                        view! {
                            <CosButton
                                size=CosButtonSize::Sm
                                class="workbench-panel-entry"
                                test_id="workspace-open-panel"
                                aria_expanded=Signal::derive(move || project_store.panel_open.get())
                                on_click=Callback::new(move |_| {
                                    if project_store.panel_open.get() {
                                        set_panel_param.set(Some("closed".to_string()));
                                    } else {
                                        set_panel_param.set(Some(project_store.active_tab.get_untracked().to_string()));
                                    }
                                })
                            >
                                {move || i18n.t("navigation.sources")}
                                <span class="workbench-pending" data-testid="source-pending-indicator"
                                    hidden=move || !project_store.busy.get() && !project_store.documents.get().iter().any(|d| d.status != "completed")>"•"</span>
                                <span class="workbench-pending" data-testid="note-draft-indicator"
                                    hidden=move || project_store.new_note_title.get().is_empty() && project_store.new_note_content.get().is_empty()
                                    title=move || i18n.t("workbench.noteDraft") aria-label=move || i18n.t("workbench.noteDraft")>"•"</span>
                            </CosButton>
                            <a href=share_href class="workbench-analyze-link" data-testid="goto-share">
                                {move || i18n.t("navigation.share")}
                            </a>
                        }
                    })}
                </ContextTopBar>
            </Show>
            <main
                class=move || {
                    if model.with(|m| m.manager().active.messages.is_empty())
                        && !history_loading.get()
                        && !is_shared
                    {
                        "chat-canvas is-hero"
                    } else {
                        "chat-canvas"
                    }
                }
                aria-label=move || i18n.t("chat.canvasLabel")
                data-testid="chat-canvas"
            >
                {move || (!embedded).then(|| view! { <h1 class="sr-only">{move || page_label.get()}</h1> })}
                <section
                    class="chat-transcript"
                    aria-label=move || i18n.t("chat.transcriptLabel")
                    data-testid="chat-transcript"
                    node_ref=transcript_ref
                    on:scroll=move |_| on_transcript_scroll(transcript_ref, follow_bottom, far_from_bottom, last_scroll_top)
                >
                    <Show when=move || {
                        model.with(|m| m.manager().active.messages.is_empty())
                            && !history_loading.get()
                            && !is_shared
                    }>
                        <div class="chat-hero" data-testid="chat-hero">
                            <div class="chat-hero-context" data-testid="chat-hero-context">
                                <button
                                    type="button"
                                    class="chat-hero-project"
                                    data-testid="chat-hero-project"
                                    aria-controls="chat-session-drawer"
                                    aria_expanded=move || navigation.open.get()
                                    on:click=move |_| navigation.toggle()
                                >
                                    {move || hero_project.get()}
                                </button>
                                <Show when=move || hero_has_scope.get()>
                                    <span class="chat-hero-dot" aria-hidden="true">"·"</span>
                                    <span data-testid="chat-hero-scope">{move || hero_scope.get()}</span>
                                </Show>
                                <span class="chat-hero-dot" aria-hidden="true">"·"</span>
                                <span data-testid="chat-hero-mode">{move || hero_mode.get()}</span>
                            </div>
                            <p class="chat-hero-title">{move || {
                                hero_title
                                    .map(|s| s.get())
                                    .filter(|t| !t.is_empty())
                                    .unwrap_or_else(|| i18n.t("chat.heroTitle"))
                            }}</p>
                            <ul class="chat-hero-examples" data-testid="chat-hero-examples">
                                {hero_examples
                                    .iter()
                                    .map(|key| {
                                        let key = *key;
                                        view! {
                                            <li>
                                                <button
                                                    type="button"
                                                    class="chat-hero-example"
                                                    data-testid=format!("chat-hero-example-{key}")
                                                    on:click=move |_| composer.set(i18n.t(key))
                                                >
                                                    {i18n.t(key)}
                                                </button>
                                            </li>
                                        }
                                    })
                                    .collect::<Vec<_>>()}
                            </ul>
                            <Show when=move || hero_has_docs.get()>
                                <div class="chat-hero-sources" data-testid="chat-hero-sources">
                                    {move || project_store.documents.get().iter().take(3).map(|doc| {
                                        let doc_id = doc.id.clone();
                                        let name = doc.file_name.clone();
                                        let status = i18n.t(match doc.status.as_str() {
                                            "completed" => "dashboardStatusReady",
                                            "failed" | "upload_invalid" => "dashboardStatusFailed",
                                            _ => "dashboardStatusProcessing",
                                        });
                                        view! {
                                            <button
                                                type="button"
                                                class="chat-hero-source"
                                                data-testid="chat-hero-source"
                                                on:click=move |_| open_source.run(doc_id.clone())
                                            >
                                                <IconView kind=Icon::File size=15/>
                                                <span class="chat-hero-source-name">{name}</span>
                                                <span class="chat-hero-source-status">{status}</span>
                                            </button>
                                        }
                                    }).collect::<Vec<_>>()}
                                </div>
                            </Show>
                        </div>
                    </Show>
                    <Show when=move || history_loading.get()>
                        <p class="chat-empty" data-testid="history-loading">{move || i18n.t("chat.historyLoading")}</p>
                    </Show>
                    <For
                        each=move || model.with(|m| m.manager().active.messages.clone())
                        // message_id 参与 key：流落终回填持久化 id（None→Some）时行重建，
                        // 「编辑并重发」入口随新快照出现（For 不追踪字段级变更）。
                        key=|message| (message.id.clone(), message.message_id)
                        children=move |message| {
                            message_view(
                                message,
                                composer,
                                retry_cb,
                                last_assistant_id,
                                can_retry,
                                live_needs_retry,
                                pending_edit,
                                can_edit,
                                !embedded,
                                resume_cb,
                            )
                        }
                    />

                    // B10：进度活动 / 推理摘要 / 状态行三处过程指示合并为
                    // 回答上方一条折叠条；Done 后由消息侧 thinking 条接管。
                    <Show when=move || model.with(|m| !matches!(
                        m.live_turn().status,
                        TurnStatus::Idle | TurnStatus::Done
                    ))>
                        {move || {
                            let turn = model.with(|m| m.live_turn().clone());
                            let folded = progress_folded(&turn);
                            let open = progress_manual.get().unwrap_or(!folded);
                            view! {
                                <section
                                    class="chat-thinking"
                                    aria-label=move || i18n.t("chat.thinkingLabel")
                                    data-collapsed=if open { "false" } else { "true" }
                                    data-testid="thinking-bar"
                                >
                                    <button
                                        type="button"
                                        class="chat-thinking-toggle"
                                        data-testid="progress-toggle"
                                        aria-expanded=open
                                        on:click=move |_| progress_manual.set(Some(!open))
                                    >
                                        <span class="chat-thinking-label" data-testid="status-line">
                                            {model.with(status_line)}
                                        </span>
                                        <span class="chat-thinking-sep" aria-hidden="true">"·"</span>
                                        <span class="chat-elapsed" data-testid="workspace-progress-elapsed">
                                            {i18n.tf("chat.elapsedLabel", &[("t", &format_elapsed(elapsed_secs.get()))])}
                                        </span>
                                        <span class="chat-progress-chevron" aria-hidden="true">
                                            {if open { "▾" } else { "▸" }}
                                        </span>
                                    </button>
                                    {open.then(|| view! {
                                        <div class="chat-thinking-body">
                                            {(!activities_for_display(&turn.activities).is_empty()).then(|| view! {
                                                <ul class="chat-thinking-steps" data-testid="activity-steps">
                                                    {activities_for_display(&turn.activities)
                                                        .into_iter()
                                                        .map(|row| view! {
                                                            <li>
                                                                <span class="chat-activity-title">{activity_label(i18n, &row)}</span>
                                                                {activity_detail(i18n, &row).map(|detail| view! {
                                                                    <span class="chat-activity-detail">{detail}</span>
                                                                })}
                                                            </li>
                                                        })
                                                        .collect_view()}
                                                </ul>
                                            })}
                                            {(!turn.reasoning_summary.is_empty()).then(|| view! {
                                                <div
                                                    class="chat-reasoning"
                                                    aria-label=move || i18n.t("chat.reasoningSummary")
                                                    data-testid="reasoning-region"
                                                >
                                                    <p>{turn.reasoning_summary.clone()}</p>
                                                </div>
                                            })}
                                        </div>
                                    })}
                                </section>
                            }
                        }}
                    </Show>

                    <Show when=move || {
                        // Done 之后答案由 appended message 承载；继续渲染 live 气泡
                        // 会让同一条回答在转录里出现两次。
                        model.with(|m| !matches!(
                            m.live_turn().status,
                            TurnStatus::Idle | TurnStatus::Done
                        ))
                    }>
                        <article class="chat-message chat-live" data-role="assistant">
                            <div
                                class=move || {
                                    if model.with(|m| {
                                        matches!(m.live_turn().status, TurnStatus::Streaming)
                                    }) {
                                        "chat-md chat-live-answer is-streaming"
                                    } else {
                                        "chat-md chat-live-answer"
                                    }
                                }
                                aria-live="polite"
                                data-testid="live-answer"
                                data-source-chars=move || {
                                    model
                                        .with(|m| m.live_turn().answer_text.chars().count())
                                        .to_string()
                                }
                                inner_html=move || live_render.get().html
                                on:click=move |ev| on_markdown_click(ev, active_cite, Some(open_source))
                            ></div>
                        </article>
                    </Show>

                    // Done 时 notice / tool cards / 网页来源已由 appended message 渲染，
                    // live_turn 侧的同一批装饰会重复，故只对未完成 turn 渲染。
                    {move || {
                        if model.with(|m| matches!(m.live_turn().status, TurnStatus::Done)) {
                            None
                        } else {
                            let turn = model.with(|m| m.live_turn().clone());
                            Some(notice_view(turn.degrade_reasons, turn.guarded))
                        }
                    }}

                    {move || {
                        match model.with(|m| m.live_turn().status.clone()) {
                            TurnStatus::Error { code, message } => {
                                // 已知 transport code 走本地化文案；未知 code 透传服务端
                                // message。原始 code+message 留在 title 供诊断。
                                let reason_key = format!("chat.errorReason.{code}");
                                let reason = if crate::i18n::catalog_has(&reason_key) {
                                    crate::i18n::t_now(&reason_key)
                                } else {
                                    message.clone()
                                };
                                Some(view! {
                                    <p
                                        class="chat-error"
                                        role="alert"
                                        data-testid="chat-error"
                                        title=format!("{code}: {message}")
                                    >
                                        {crate::i18n::tf_now(
                                            "chat.requestFailed",
                                            &[("reason", &reason)],
                                        )}
                                    </p>
                                })
                            }
                            _ => None,
                        }
                    }}

                    // B10：取消/失败等「终态无消息」的回合，重试入口落在回答位
                    // 的操作行——此时全页唯一的重新生成按钮（消息侧此时隐藏）。
                    <Show when=move || model.with(|m| matches!(
                        m.live_turn().status,
                        TurnStatus::Cancelled | TurnStatus::Error { .. }
                    ))>
                        <div class="chat-message-actions" data-testid="live-retry-row">
                            <CosButton
                                icon=Icon::Retry
                                size=CosButtonSize::Sm
                                test_id="regenerate-answer-button"
                                disabled=move || !can_retry.get()
                                on_click=Callback::new(move |_| retry_cb.run(()))
                            >
                                {move || i18n.t("chat.regenerateAnswer")}
                            </CosButton>
                        </div>
                    </Show>

                    <Show when=move || {
                        !live_render.get().cards.is_empty()
                            && !model.with(|m| matches!(m.live_turn().status, TurnStatus::Done))
                    }>
                        <details
                            class="chat-citations"
                            data-testid="citations-region"
                        >
                            <summary>
                                {move || {
                                    let n = live_render.get().cards.len();
                                    format!("{} · {}", i18n.t("chat.citationsLabel"), n)
                                }}
                            </summary>
                            <ul class="chat-cite-cards">
                                <For
                                    each=move || live_render.get().cards
                                    key=|card| card.key.clone()
                                    children=move |card| source_card_view(card, active_cite, Some(open_source))
                                />
                            </ul>
                        </details>
                    </Show>

                </section>

                // 匿名分享会话（share_challenge 存在）是合法通路；其余未登录时
                // 用登录引导替代不可用的输入框，避免发送后才发现 401。
                <Show
                    when=move || {
                        token.with(|value| value.is_empty()) && share_challenge.is_none()
                    }
                    fallback=move || {
                        view! {
                            {move || pending_edit.get().map(|mid| {
                                let trailing = model.with(|m| {
                                    let msgs = &m.manager().active.messages;
                                    msgs.iter()
                                        .position(|x| x.message_id == Some(mid))
                                        .map(|p| msgs.len() - p - 1)
                                        .unwrap_or(0)
                                });
                                view! {
                                    <p class="chat-composer-hint" data-testid="edit-pending-hint">
                                        {i18n.tf("chat.editPending", &[("n", &trailing.to_string())])}
                                        <button
                                            type="button"
                                            class="chat-edit-cancel"
                                            data-testid="cancel-edit"
                                            on:click=move |_| pending_edit.set(None)
                                        >
                                            {i18n.t("chat.editCancel")}
                                        </button>
                                    </p>
                                }
                            })}
                            <ChatComposer
                                value=composer
                                streaming=Signal::derive(is_streaming)
                                locked=Signal::derive(composer_locked)
                                history_loading=history_loading
                                files_blocked=files_blocked
                                ready_count=ready_count
                                knowledge_chat=knowledge_chat
                                attachments=attachments
                                epoch=Signal::derive(move || model.with(|m| m.manager().conversation_epoch))
                                attach_disabled=attach_disabled
                                capabilities=capabilities
                                capabilities_manual=capabilities_manual
                                on_submit=send_cb
                                on_stop=stop_cb
                            />
                        }
                    }
                >
                    <div class="chat-composer-auth-gate" data-testid="composer-auth-gate">
                        <a
                            class="chat-composer-auth-link"
                            href=Signal::derive(move || format!("/login?next={}", web_sdk::encode_uri_component(&location.pathname.get())))
                            data-testid="composer-signin-link"
                        >
                            {move || i18n.t("chat.signInToSend")}
                        </a>
                    </div>
                </Show>
                <Show when=move || attachment_error.get()>
                    <p role="alert" class="chat-file-error">{move || i18n.t("chat.attachmentContextLimit")}</p>
                </Show>
                <button
                    type="button"
                    class="chat-scroll-bottom"
                    data-testid="scroll-to-bottom"
                    hidden=move || !far_from_bottom.get()
                    on:click=move |_| {
                        follow_bottom.set(true);
                        far_from_bottom.set(false);
                        scroll_transcript_to_bottom_smooth();
                    }
                >
                    {move || i18n.t("workspaceChatBackToBottom")}
                </button>
            </main>
            </div>
            <Show when=move || !embedded && route_workspace_id.get().is_some()>
                <ProjectPanel
                    store=project_store
                    workspace_id=Signal::derive(move || route_workspace_id.get().unwrap_or_default())
                />
            </Show>
            {let navigate = navigate.clone(); let navigate_del = navigate.clone(); (!embedded).then(move || view! {
                <SearchPalette
                    open=palette_open
                    projects=Signal::derive(move || workspaces.get())
                    sessions=Signal::derive(move || model.with(|m| m.manager().session_list.clone()))
                />
                // 项目改名
                <AppDialog
                    open=Signal::derive(move || rename_project.get().is_some())
                    title_key="nav.renameProject"
                    test_id="rename-project-dialog"
                    on_close=Callback::new(move |_| rename_project.set(None))
                >
                    <input
                        type="text"
                        data-testid="rename-project-input"
                        prop:value=move || rename_project_value.get()
                        on:input=move |ev| rename_project_value.set(event_target_value(&ev))
                    />
                    <div class="cos-btn-row">
                        <CosButton on_click=Callback::new(move |_| rename_project.set(None))>
                            {move || i18n.t("commonCancel")}
                        </CosButton>
                        <CosButton kind=CosButtonKind::Primary test_id="rename-project-confirm" disabled=move || rail_action_busy.get() on_click=Callback::new(move |_| {
                                let Some(pid) = rename_project.get_untracked() else { return; };
                                let name = rename_project_value.get().trim().to_string();
                                if name.is_empty() { return; }
                                let description = workspaces.with_untracked(|list| {
                                    list.iter().find(|w| w.id == pid).map(|w| w.description.clone()).unwrap_or_default()
                                });
                                let tok = token.get_untracked();
                                if tok.is_empty() { return; }
                                rail_action_busy.set(true);
                                leptos::task::spawn_local(async move {
                                    let result = BrowserRestClient::new(&poc_api_base(), Some(tok))
                                        .update_workspace(&pid, &name, &description)
                                        .await;
                                    rail_action_busy.set(false);
                                    match result {
                                        Ok(_) => {
                                            workspaces_gen.update(|n| *n += 1);
                                            project_store.refresh_gen.update(|n| *n += 1);
                                            rename_project.set(None);
                                        }
                                        Err(err) => rail_action_error.set(Some(crate::errors::describe_transport(&err))),
                                    }
                                });
                            })>
                            {move || i18n.t("commonSave")}
                        </CosButton>
                    </div>
                </AppDialog>
                // 项目删除（二次确认；删除当前项目时退回 /chat）
                <AppDialog
                    open=Signal::derive(move || delete_project.get().is_some())
                    title_key="nav.deleteProject"
                    test_id="delete-project-dialog"
                    on_close=Callback::new(move |_| delete_project.set(None))
                >
                    <p class="chat-error">{move || {
                        delete_project.get().map(|ws| i18n.tf("nav.deleteProjectConfirm", &[("name", &project_display(&i18n, &ws))]))
                    }}</p>
                    <div class="cos-btn-row">
                        <CosButton on_click=Callback::new(move |_| delete_project.set(None))>
                            {move || i18n.t("commonCancel")}
                        </CosButton>
                        <CosButton kind=CosButtonKind::Danger test_id="delete-project-confirm" disabled=move || rail_action_busy.get() on_click=Callback::new(move |_| {
                                let Some(ws) = delete_project.get_untracked() else { return; };
                                let tok = token.get_untracked();
                                if tok.is_empty() { return; }
                                rail_action_busy.set(true);
                                let navigate = navigate.clone();
                                leptos::task::spawn_local(async move {
                                    let result = BrowserRestClient::new(&poc_api_base(), Some(tok.clone()))
                                        .delete_workspace(&ws.id)
                                        .await;
                                    rail_action_busy.set(false);
                                    match result {
                                        Ok(()) => {
                                            delete_project.set(None);
                                            workspaces_gen.update(|n| *n += 1);
                                            spawn_refresh_sessions(model, Some(tok), None, Some(workspaces_gen));
                                            if route_workspace_id.get_untracked().as_deref() == Some(ws.id.as_str()) {
                                                navigate("/chat", NavigateOptions { scroll: false, ..Default::default() });
                                            }
                                        }
                                        Err(err) => rail_action_error.set(Some(crate::errors::describe_transport(&err))),
                                    }
                                });
                            })>
                            {move || i18n.t("commonConfirmDelete")}
                        </CosButton>
                    </div>
                </AppDialog>
                // 会话改名
                <AppDialog
                    open=Signal::derive(move || rename_session.get().is_some())
                    title_key="nav.renameSession"
                    test_id="rename-session-dialog"
                    on_close=Callback::new(move |_| rename_session.set(None))
                >
                    <input
                        type="text"
                        data-testid="rename-session-input"
                        prop:value=move || rename_session_value.get()
                        on:input=move |ev| rename_session_value.set(event_target_value(&ev))
                    />
                    <div class="cos-btn-row">
                        <CosButton on_click=Callback::new(move |_| rename_session.set(None))>
                            {move || i18n.t("commonCancel")}
                        </CosButton>
                        <CosButton kind=CosButtonKind::Primary test_id="rename-session-confirm" disabled=move || rail_action_busy.get() on_click=Callback::new(move |_| {
                                let Some(sid) = rename_session.get_untracked() else { return; };
                                let title = rename_session_value.get().trim().to_string();
                                if title.is_empty() { return; }
                                let tok = token.get_untracked();
                                if tok.is_empty() { return; }
                                rail_action_busy.set(true);
                                leptos::task::spawn_local(async move {
                                    let result = BrowserRestClient::new(&poc_api_base(), Some(tok.clone()))
                                        .update_session(&sid, Some(&title), None)
                                        .await;
                                    rail_action_busy.set(false);
                                    match result {
                                        Ok(_) => {
                                            spawn_refresh_sessions(model, Some(tok), None, Some(workspaces_gen));
                                            rename_session.set(None);
                                        }
                                        Err(err) => rail_action_error.set(Some(crate::errors::describe_transport(&err))),
                                    }
                                });
                            })>
                            {move || i18n.t("commonSave")}
                        </CosButton>
                    </div>
                </AppDialog>
                // 会话删除（后端无恢复接口，二次确认后硬删；删除当前会话时退回容器页）
                <AppDialog
                    open=Signal::derive(move || delete_session_pending.get().is_some())
                    title_key="nav.deleteSession"
                    test_id="delete-session-dialog"
                    on_close=Callback::new(move |_| {
                        delete_session_error.set(None);
                        delete_session_pending.set(None);
                    })
                >
                    <p class="chat-error">{move || {
                        delete_session_pending.get().map(|pending| i18n.tf("nav.deleteSessionConfirm", &[("name", &pending.title)]))
                    }}</p>
                    {move || delete_session_error.get().map(|message| {
                        view! { <p role="alert" class="chat-error" data-testid="delete-session-error">{message}</p> }
                    })}
                    <div class="cos-btn-row">
                        <CosButton on_click=Callback::new(move |_| {
                            delete_session_error.set(None);
                            delete_session_pending.set(None);
                        })>
                            {move || i18n.t("commonCancel")}
                        </CosButton>
                        <CosButton kind=CosButtonKind::Danger test_id="delete-session-confirm" disabled=move || rail_action_busy.get() on_click=Callback::new(move |_| {
                                let Some(pending) = delete_session_pending.get_untracked() else { return; };
                                let tok = token.get_untracked();
                                if tok.is_empty() { return; }
                                rail_action_busy.set(true);
                                delete_session_error.set(None);
                                let navigate = navigate_del.clone();
                                leptos::task::spawn_local(async move {
                                    let result = BrowserRestClient::new(&poc_api_base(), Some(tok.clone()))
                                        .delete_session(&pending.session_id)
                                        .await;
                                    rail_action_busy.set(false);
                                    match result {
                                        Ok(()) => {
                                            delete_session_pending.set(None);
                                            spawn_refresh_sessions(model, Some(tok), None, Some(workspaces_gen));
                                            let still_current = model.with_untracked(|m| {
                                                m.manager().active.session_id.as_deref() == Some(pending.session_id.as_str())
                                            });
                                            if still_current {
                                                let dest = pending.workspace_id.map(|w| format!("/chat/p/{w}")).unwrap_or_else(|| "/chat".to_string());
                                                navigate(&dest, NavigateOptions { scroll: false, ..Default::default() });
                                            }
                                        }
                                        Err(err) => delete_session_error.set(Some(crate::errors::describe_transport(&err))),
                                    }
                                });
                            })>
                            {move || i18n.t("commonConfirmDelete")}
                        </CosButton>
                    </div>
                </AppDialog>
                // 编辑并重发确认：服务端截断成功后才更新本地视图并重发；
                // 失败留在框内，历史保持不变。
                <AppDialog
                    open=Signal::derive(move || edit_confirm.get().is_some())
                    title_key="chat.editResendTitle"
                    test_id="edit-resend-dialog"
                    on_close=Callback::new(move |_| {
                        edit_error.set(None);
                        edit_confirm.set(None);
                    })
                >
                    <p class="chat-error">{move || {
                        let trailing = edit_confirm.get().and_then(|mid| {
                            model.with(|m| {
                                let msgs = &m.manager().active.messages;
                                msgs.iter()
                                    .position(|x| x.message_id == Some(mid))
                                    .map(|p| msgs.len() - p - 1)
                            })
                        }).unwrap_or(0);
                        i18n.tf("chat.editResendConfirm", &[("n", &trailing.to_string())])
                    }}</p>
                    {move || edit_error.get().map(|message| {
                        view! { <p role="alert" class="chat-error" data-testid="edit-resend-error">{message}</p> }
                    })}
                    <div class="cos-btn-row">
                        <CosButton on_click=Callback::new(move |_| {
                            edit_error.set(None);
                            edit_confirm.set(None);
                        })>
                            {move || i18n.t("commonCancel")}
                        </CosButton>
                        <CosButton kind=CosButtonKind::Danger test_id="edit-resend-confirm" disabled=move || edit_busy.get() on_click=Callback::new(move |_| {
                                let Some(mid) = edit_confirm.get_untracked() else { return; };
                                let Some(sid) = model.with_untracked(|m| m.manager().active.session_id.clone()) else { return; };
                                let tok = token.get_untracked();
                                if tok.is_empty() { return; }
                                edit_busy.set(true);
                                edit_error.set(None);
                                leptos::task::spawn_local(async move {
                                    let result = BrowserRestClient::new(&poc_api_base(), Some(tok))
                                        .truncate_messages(&sid, mid)
                                        .await;
                                    edit_busy.set(false);
                                    match result {
                                        Ok(_) => {
                                            model.update(|m| {
                                                m.truncate_history_from(mid);
                                            });
                                            pending_edit.set(None);
                                            edit_confirm.set(None);
                                            perform_send.run(());
                                        }
                                        Err(err) => edit_error.set(Some(crate::errors::describe_transport(&err))),
                                    }
                                });
                            })>
                            {move || i18n.t("chat.editResendSubmit")}
                        </CosButton>
                    </div>
                </AppDialog>
            })}
        </div>
        </div>
    }
}

fn project_display(i18n: &crate::i18n::I18n, ws: &Workspace) -> String {
    crate::components::project::project_display_name(i18n, ws)
}

/// localStorage 持久化的布尔开关（首读在客户端 Effect 内做，SSR 安全）。
fn persisted_flag(key: &'static str) -> RwSignal<bool> {
    let flag = RwSignal::new(false);
    Effect::new(move |_| {
        #[cfg(target_arch = "wasm32")]
        if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
            flag.set(storage.get_item(key).ok().flatten().as_deref() == Some("true"));
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = key;
    });
    flag
}

fn persist_flag(key: &str, value: bool) {
    #[cfg(target_arch = "wasm32")]
    if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = storage.set_item(key, &value.to_string());
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (key, value);
}

fn load_expanded_projects() -> HashSet<String> {
    #[cfg(target_arch = "wasm32")]
    if let Some(raw) = web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item("context-os.rail.projects.expanded").ok().flatten())
    {
        if let Ok(ids) = serde_json::from_str::<HashSet<String>>(&raw) {
            return ids;
        }
    }
    HashSet::new()
}

fn persist_expanded(set: &HashSet<String>) {
    #[cfg(target_arch = "wasm32")]
    if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        if let Ok(raw) = serde_json::to_string(set) {
            let _ = storage.set_item("context-os.rail.projects.expanded", &raw);
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = set;
}

fn message_view(
    message: ConversationMessage,
    composer: RwSignal<String>,
    on_regenerate: Callback<()>,
    last_assistant_id: Signal<Option<String>>,
    can_regenerate: Signal<bool>,
    live_needs_retry: Signal<bool>,
    pending_edit: RwSignal<Option<i64>>,
    can_edit: Signal<bool>,
    allow_edit: bool,
    on_resume: Callback<()>,
) -> impl IntoView {
    let active_cite = expect_context::<RwSignal<Option<String>>>();
    let open_source = use_context::<Callback<String>>();
    let role = match message.role {
        MessageRole::User => "user",
        MessageRole::Assistant => "assistant",
    };
    let i18n = use_i18n();
    let role_label = match message.role {
        MessageRole::User => i18n.t("chat.roleUser"),
        MessageRole::Assistant => i18n.t("chat.roleAssistant"),
    };
    let role_aria = role_label.clone();
    let reasoning = message.reasoning.clone();
    let thinking_activities = message.activities.clone();
    let thinking_secs = message.thinking_secs;
    let rendered = if message.role == MessageRole::Assistant {
        Some(render_message_answer(&message.content, &message.citations))
    } else {
        None
    };
    let html = rendered.as_ref().map(|value| value.html.clone());
    let cards = rendered.map(|value| value.cards).unwrap_or_default();
    let edit_text = message.content.clone();
    let is_user = message.role == MessageRole::User;
    view! {
        <article class="chat-message" data-role=role data-testid="chat-message" aria-label=role_aria>
            {(!message.attachment_names.is_empty()).then(|| view! {
                <p class="chat-composer-hint" data-testid="message-attachments">{i18n.tf("chat.attachmentHistory", &[("names", &message.attachment_names.join(", "))])}</p>
            })}
            // B10：完成态的思考过程条在回答上方，展开可见推理摘要与过程步骤。
            {(reasoning.is_some() || !thinking_activities.is_empty()).then(|| {
                let label = match thinking_secs {
                    Some(secs) => i18n.tf(
                        "chat.thoughtElapsed",
                        &[("t", &format_elapsed(secs))],
                    ),
                    None => i18n.t("chat.thoughtDone"),
                };
                view! {
                    <details class="chat-thinking chat-message-thinking" data-testid="message-thinking">
                        <summary>
                            <span class="chat-thinking-label">{label}</span>
                        </summary>
                        <div class="chat-thinking-body">
                            {(!activities_for_display(&thinking_activities).is_empty()).then(|| view! {
                                <ul class="chat-thinking-steps">
                                    {activities_for_display(&thinking_activities)
                                        .into_iter()
                                        .map(|row| view! {
                                            <li>
                                                <span class="chat-activity-title">{activity_label(i18n, &row)}</span>
                                                {activity_detail(i18n, &row).map(|detail| view! {
                                                    <span class="chat-activity-detail">{detail}</span>
                                                })}
                                            </li>
                                        })
                                        .collect_view()}
                                </ul>
                            })}
                            {reasoning.map(|text| view! { <p class="chat-thinking-summary">{text}</p> })}
                        </div>
                    </details>
                }
            })}
            {if let Some(html) = html {
                view! {
                    <div
                        class="chat-md chat-message-content"
                        inner_html=html
                        data-source-chars=message.content.chars().count().to_string()
                        on:click=move |ev| on_markdown_click(ev, active_cite, open_source)
                    ></div>
                }
                .into_any()
            } else {
                view! {
                    <div class="chat-message-content">{message.content.clone()}</div>
                }
                .into_any()
            }}
            // 编辑并重发：仅持久化的用户消息可编辑；embedded 曲面隐藏入口，
            // 流式/历史加载期禁用。点击回填输入框并记录 pending_edit，
            // 发送时被确认框拦截（真截断，非预填）。
            {is_user.then(|| {
                view! {
                    <div class="chat-message-actions">
                        <ChatCopyButton content=message.content.clone() label_key="workspaceChatActionCopy" test_id="copy-user-message"/>
                        {allow_edit.then(|| {
                            message.message_id.map(|mid| {
                                view! {
                                    <CosIconButton
                                        icon=Icon::Pencil
                                        size=CosButtonSize::Sm
                                        test_id="edit-user-message"
                                        aria_label=move || i18n.t("workspaceChatActionEdit")
                                        disabled=move || !can_edit.get()
                                        on_click=Callback::new(move |_| {
                                            pending_edit.set(Some(mid));
                                            composer.set(edit_text.clone());
                                        })
                                    />
                                }
                            })
                        })}
                    </div>
                }
            })}
            {notice_view(message.degrade_reasons.clone(), message.guarded)}
            {(!cards.is_empty()).then(|| {
                let n = cards.len();
                view! {
                    <details class="chat-citations-fold">
                        <summary>
                            {format!("{} · {}", i18n.t("chat.citationsLabel"), n)}
                        </summary>
                        <ul class="chat-cite-cards chat-message-citations">
                            {cards
                                .into_iter()
                                .map(|card| source_card_view(card, active_cite, open_source))
                                .collect::<Vec<_>>()}
                        </ul>
                    </details>
                }
            })}
            {(message.role == MessageRole::Assistant && message.resume_state.is_some()).then(|| {
                let this_id = message.id.clone();
                view! {
                    <CosButton
                        size=CosButtonSize::Sm
                        test_id="resume-retrieval"
                        disabled=move || {
                            !(last_assistant_id.get().as_deref() == Some(this_id.as_str())
                                && !live_needs_retry.get())
                        }
                        on_click=Callback::new(move |_| on_resume.run(()))
                    >
                        {move || i18n.t("chat.resumeRetrieval")}
                    </CosButton>
                }
            })}
            {(message.role == MessageRole::Assistant).then(|| {
                let this_id = message.id.clone();
                view! {
                    <MessageActions
                        content=message.content.clone()
                        session_id=message.session_id.clone()
                        message_id=message.message_id
                        on_regenerate=on_regenerate
                        regenerate_visible=Signal::derive(move || {
                            last_assistant_id.get().as_deref() == Some(this_id.as_str())
                                && !live_needs_retry.get()
                        })
                        regenerate_enabled=can_regenerate
                    />
                }
            })}
        </article>
    }
}

/// 活动行标签：title 是后端 WorkFact 的 progress.* i18n 键，查不到时回退
/// 通用文案（不上屏内部 id）；同相动作合并计数 ×N。
fn activity_label(i18n: crate::i18n::I18n, row: &DisplayActivity) -> String {
    let mut label = match i18n.t(&row.title) {
        translated if translated == row.title => i18n.t("chat.activityFallback"),
        translated => translated,
    };
    if row.repeat > 1 {
        label = format!("{label} ×{}", row.repeat);
    }
    label
}

/// 活动行子句：detail（查询片段/任务目标）+ hits 按契约模板组合，
/// 例如「数字化转型 观点」· 命中 12 条。
fn activity_detail(i18n: crate::i18n::I18n, row: &DisplayActivity) -> Option<String> {
    let hits = row.hits.map(|v| v.to_string());
    let key = match (row.detail.as_deref(), row.hits) {
        (Some(_), Some(_)) => "progress.detail.queryWithHits",
        (Some(_), None) => "progress.detail.query",
        (None, Some(_)) => "progress.detail.hitsOnly",
        (None, None) => return None,
    };
    let mut pairs: Vec<(&str, &str)> = Vec::new();
    if let Some(query) = row.detail.as_deref() {
        pairs.push(("query", query));
    }
    if let Some(n) = hits.as_deref() {
        pairs.push(("n", n));
    }
    Some(i18n.tf(key, &pairs))
}

fn status_line(model: &ChatCanvasModel) -> String {
    let i18n = use_i18n();
    match model.live_turn().status {
        TurnStatus::Idle => String::new(),
        TurnStatus::Streaming => {
            if model.live_turn().answer_started || !model.live_turn().answer_text.is_empty() {
                i18n.t("chat.statusStreaming")
            } else {
                i18n.t("chat.statusReasoning")
            }
        }
        TurnStatus::Done => i18n.t("chat.thoughtDone"),
        TurnStatus::Cancelled => i18n.t("chat.statusCancelled"),
        TurnStatus::Error { .. } => i18n.t("chat.progressError"),
    }
}

#[cfg(target_arch = "wasm32")]
fn paint_live_render(
    model: RwSignal<ChatCanvasModel>,
    live_render: RwSignal<web_sdk::RenderedAnswer>,
    last_paint: RwSignal<f64>,
) {
    let rendered = model.with(|m| {
        render_message_answer(&m.live_turn().answer_text, &m.live_turn().citations)
    });
    live_render.set(rendered);
    last_paint.set(js_sys::Date::now());
}

fn render_message_answer(text: &str, citations: &[serde_json::Value]) -> web_sdk::RenderedAnswer {
    let cites: Vec<CitationView> = citations.iter().map(CitationView::from_value).collect();
    let labels = web_sdk::AnswerLabels {
        copy_label: crate::i18n::t_now("chat.codeCopy"),
        source_label: crate::i18n::t_now("chat.sourceLabel"),
        source_deleted_label: crate::i18n::t_now("chat.sourceDeleted"),
    };
    render_assistant_answer(text, &cites, &labels)
}

fn source_card_view(
    card: SourceCard,
    active_cite: RwSignal<Option<String>>,
    open_source: Option<Callback<String>>,
) -> impl IntoView {
    use leptos::either::EitherOf3;
    let key = card.key.clone();
    let key_attr = card.key.clone();
    let seq = card.seq.to_string();
    let title = card.title.clone();
    let href = card.href.clone();
    let doc_id = card.doc_id.clone();
    let page = card.page;
    let tombstone = card.tombstone;
    let store = use_context::<ProjectStore>();
    // 后端 doc_name 存的是文档 id；来源名解析为资料列表里的真实文件名，
    // 未命中（个人会话附件、列表未加载）回落原始标题。
    let doc_title = {
        let doc_id = doc_id.clone();
        let title = title.clone();
        let i18n = use_i18n();
        move || {
            doc_id
                .as_deref()
                .zip(store)
                .and_then(|(id, store)| {
                    store
                        .documents
                        .get()
                        .into_iter()
                        .find(|doc| doc.id == id)
                        .map(|doc| doc.file_name)
                })
                .filter(|name| !name.is_empty())
                .unwrap_or_else(|| {
                    // doc_name==doc_id 时后端给的是 UUID——显示「来源」不上屏序列号
                    if Some(title.as_str()) == doc_id.as_deref() {
                        i18n.t("chat.sourceLabel")
                    } else {
                        title.clone()
                    }
                })
        }
    };
    // 首行给可读摘录；空摘录回落标题（web 引用的页面标题也走这里）。
    let excerpt = {
        let e = card.preview.split_whitespace().collect::<Vec<_>>().join(" ");
        if e.is_empty() { title.clone() } else { e }
    };
    // 右端：web 引用放域名；文档引用放 文件名·页码；墓碑放「已删除」。
    let domain = href.as_deref().and_then(|u| {
        u.split("//").nth(1).and_then(|rest| rest.split('/').next()).map(str::to_string)
    });
    let source_line = move || {
        if let Some(domain) = domain.clone() {
            return domain;
        }
        let name = doc_title();
        if tombstone {
            // 墓碑态来源名不可少——这是「什么被删了」的唯一线索
            return format!("{name} · {}", use_i18n().t("chat.sourceDeleted"));
        }
        match page {
            Some(p) => format!("{name} · {}", use_i18n().tf("chat.sourcePage", &[("page", &p.to_string())])),
            None => name,
        }
    };
    let hover = {
        let source_line = source_line.clone();
        move || source_line()
    };
    let openable = open_source.is_some() && doc_id.is_some();
    let has_href = href.is_some();
    let inner = move |kind: char| {
        let body = view! {
            <span class="chat-cite-card-seq">{seq.clone()}</span>
            <span class="chat-cite-card-excerpt">{excerpt.clone()}</span>
            <span class="chat-cite-card-source">{source_line.clone()}</span>
        };
        match kind {
            'w' => EitherOf3::A(view! {
                <a class="chat-cite-card-hit" href=href.clone().unwrap_or_default() rel="noopener noreferrer" target="_blank">
                    {body}
                </a>
            }),
            'd' => {
                let doc_id = doc_id.clone().unwrap_or_default();
                let open = open_source.expect("doc card implies open_source");
                EitherOf3::B(view! {
                    <button
                        type="button"
                        class="chat-cite-card-hit"
                        data-testid="citation-card-open"
                        on:click=move |_| open.run(doc_id.clone())
                    >
                        {body}
                    </button>
                })
            }
            _ => EitherOf3::C(view! {
                <div class="chat-cite-card-hit is-dead">{body}</div>
            }),
        }
    };
    view! {
        <li
            class=move || {
                if active_cite.get().as_deref() == Some(key.as_str()) {
                    "chat-cite-card is-active"
                } else {
                    "chat-cite-card"
                }
            }
            data-cite-card=key_attr
            data-testid="citation-card"
            title=hover
        >
            {if tombstone {
                inner('x')
            } else if has_href {
                inner('w')
            } else if openable {
                inner('d')
            } else {
                inner('x')
            }}
        </li>
    }
}

fn on_markdown_click(
    ev: leptos::ev::MouseEvent,
    active_cite: RwSignal<Option<String>>,
    open_source: Option<Callback<String>>,
) {
    if copy_code_from_click(&ev) {
        return;
    }
    on_citation_chip_click(ev, active_cite, open_source);
}

fn on_citation_chip_click(
    ev: leptos::ev::MouseEvent,
    active_cite: RwSignal<Option<String>>,
    open_source: Option<Callback<String>>,
) {
    let Some(chip) = citation_click_from_event(&ev) else {
        return;
    };
    // Web sources open the page itself. Anchoring to the citation card is the
    // wrong move for them: the list lives inside a collapsed panel, so the jump
    // is invisible while it is closed and yanks the transcript once it is open.
    if let Some(url) = chip.url {
        open_external(&url);
        return;
    }
    active_cite.set(Some(chip.key.clone()));
    scroll_cite_card(&chip.key);
    if let (Some(open), Some(doc_id)) = (open_source, chip.doc_id) {
        open.run(doc_id);
    }
}

fn notice_view(reasons: Vec<String>, guarded: bool) -> impl IntoView {
    let i18n = use_i18n();
    let joined = reasons.join(" · ");
    // 纯 degrade reasons（「检索观察 · 命中 N 份」类）是内部行话，两个界面
    // 都不展示；只保留护栏处理这类用户可理解的告知。
    let body = if guarded && !reasons.is_empty() {
        i18n.tf("chat.guardedWithReasons", &[("reasons", joined.as_str())])
    } else if guarded {
        i18n.t("chat.guarded")
    } else {
        String::new()
    };
    let show = !body.is_empty();
    view! {
        <p class="chat-notice" data-testid="chat-degrade-notice" role="status" hidden=!show>
            {body}
        </p>
    }
}

#[cfg(target_arch = "wasm32")]
fn copy_code_from_click(ev: &leptos::ev::MouseEvent) -> bool {
    use wasm_bindgen::JsCast;
    let Some(target) = ev.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else {
        return false;
    };
    let Ok(Some(button)) = target.closest("[data-testid=\"chat-code-copy\"]") else {
        return false;
    };
    let Some(block) = button.closest(".chat-code-block").ok().flatten() else {
        return false;
    };
    let Ok(Some(code)) = block.query_selector("code") else {
        return false;
    };
    let text = code.text_content().unwrap_or_default();
    if let Some(window) = web_sys::window() {
        let _ = window.navigator().clipboard().write_text(&text);
    }
    true
}

#[cfg(not(target_arch = "wasm32"))]
fn copy_code_from_click(_ev: &leptos::ev::MouseEvent) -> bool {
    false
}

fn format_elapsed(total_seconds: u32) -> String {
    if total_seconds < 60 {
        format!("{total_seconds}s")
    } else {
        format!("{}m {}s", total_seconds / 60, total_seconds % 60)
    }
}

fn on_transcript_scroll(
    transcript_ref: NodeRef<leptos::html::Section>,
    follow_bottom: RwSignal<bool>,
    far_from_bottom: RwSignal<bool>,
    last_scroll_top: RwSignal<i32>,
) {
    #[cfg(target_arch = "wasm32")]
    {
        let Some(node) = transcript_ref.get() else {
            return;
        };
        let el: &web_sys::HtmlElement = &node;
        let remaining = el.scroll_height() - el.scroll_top() - el.client_height();
        let scroll_top = el.scroll_top();
        let scrolled_up = scroll_top < last_scroll_top.get_untracked();
        last_scroll_top.set(scroll_top);
        // 任一上滚即松跟随闩（不论离底多近）：流式期间不拉回用户阅读位置；
        // 只有向下滚回贴底区才重新闩上。程序化 set_scroll_top 是向下滚动，
        // 不会误松闩。
        follow_bottom.set(!scrolled_up && remaining < 64);
        // 「回到最新」浮钮只在离底超过一屏时出现。
        far_from_bottom.set(remaining > el.client_height());
    }
    let _ = (transcript_ref, follow_bottom, far_from_bottom, last_scroll_top);
}

fn scroll_transcript_to_bottom() {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(document) = web_sys::window().and_then(|w| w.document()) {
            if let Ok(Some(scroller)) = document.query_selector("[data-testid=\"chat-transcript\"]")
            {
                scroller.set_scroll_top(scroller.scroll_height());
            }
        }
    }
}

/// 浮钮点击走平滑滚动；流式跟随仍用瞬时定位避免追赶动画。
/// prefers-reduced-motion 下退化为瞬时定位，与全局动效降级一致。
fn scroll_transcript_to_bottom_smooth() {
    #[cfg(target_arch = "wasm32")]
    {
        let Some(window) = web_sys::window() else { return; };
        let reduce = window
            .match_media("(prefers-reduced-motion: reduce)")
            .ok()
            .flatten()
            .map(|m| m.matches())
            .unwrap_or(false);
        if let Some(document) = window.document() {
            if let Ok(Some(scroller)) = document.query_selector("[data-testid=\"chat-transcript\"]")
            {
                let options = web_sys::ScrollToOptions::new();
                options.set_top(scroller.scroll_height() as f64);
                options.set_behavior(if reduce { web_sys::ScrollBehavior::Instant } else { web_sys::ScrollBehavior::Smooth });
                scroller.scroll_to_with_scroll_to_options(&options);
            }
        }
    }
}

struct CiteChipClick {
    key: String,
    doc_id: Option<String>,
    /// Present for web sources; the chip opens this page on click.
    url: Option<String>,
}

#[cfg(target_arch = "wasm32")]
fn citation_click_from_event(ev: &leptos::ev::MouseEvent) -> Option<CiteChipClick> {
    use wasm_bindgen::JsCast;
    let target = ev.target()?.dyn_into::<web_sys::Element>().ok()?;
    let chip = target.closest("[data-cite-key]").ok()??;
    let key = chip.get_attribute("data-cite-key")?;
    let doc_id = chip
        .get_attribute("data-cite-doc")
        .filter(|id| !id.is_empty());
    // Rendered only for URLs that already passed the href allowlist in web-sdk.
    let url = chip
        .get_attribute("data-cite-url")
        .filter(|url| !url.is_empty());
    Some(CiteChipClick { key, doc_id, url })
}

#[cfg(not(target_arch = "wasm32"))]
fn citation_click_from_event(_ev: &leptos::ev::MouseEvent) -> Option<CiteChipClick> {
    None
}

#[cfg(target_arch = "wasm32")]
fn open_external(url: &str) {
    if let Some(window) = web_sys::window() {
        let _ = window.open_with_url_and_target_and_features(url, "_blank", "noopener,noreferrer");
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn open_external(_url: &str) {}

#[cfg(target_arch = "wasm32")]
fn scroll_cite_card(key: &str) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };
    let escaped = key.replace('\\', "\\\\").replace('"', "\\\"");
    let Ok(Some(card)) = document.query_selector(&format!("[data-cite-card=\"{escaped}\"]")) else {
        return;
    };
    card.scroll_into_view_with_bool(true);
}

#[cfg(not(target_arch = "wasm32"))]
fn scroll_cite_card(_key: &str) {}

/// 启动一条聊天流。浏览器 Fetch/SSE，事件进同一 reducer。
/// 任务内只允许访问 App 级 model、Router 级 navigate 与 window.location。
fn spawn_chat_stream(
    model: RwSignal<ChatCanvasModel>,
    turn: PreparedUserTurn,
    token: Option<String>,
    navigate: impl Fn(&str, NavigateOptions) + Clone + 'static,
    ws_gen: Option<RwSignal<u64>>,
    elapsed_secs: RwSignal<u32>,
) {
    elapsed_secs.set(0);
    leptos::task::spawn_local(async move {
        let is_shared = turn.request.source_type.as_deref() == Some("share");
        let client = ChatClient::new(BrowserHttpTransport::new(&poc_api_base(), token.clone()));
        let scope = turn.stream_scope;
        match client.stream(turn.request, turn.cancellation).await {
            Ok(mut stream) => {
                while let Some(item) = stream.next().await {
                    match item {
                        Ok(event) => {
                            // 分享面不透出逐 token 推理：活动步骤已提供过程感，
                            // 细粒度 CoT 文本只留给 owner 工作台。
                            if is_shared
                                && matches!(
                                    event,
                                    contracts::chat::ChatEvent::ReasoningSummaryDelta { .. }
                                )
                            {
                                continue;
                            }
                            let accepted = model.write().on_event(scope, event);
                            if accepted {
                                // Done 落定后把本轮耗时写到刚追加的助手消息上，
                                // 消息侧「已思考 · 用时 Xs」条据此渲染。
                                if model.with(|m| matches!(m.live_turn().status, TurnStatus::Done)) {
                                    let secs = elapsed_secs.get_untracked();
                                    model.update(|m| m.stamp_thinking_secs(secs));
                                }
                                if !is_shared {
                                    maybe_navigate_to_session(model, &navigate);
                                }
                            }
                        }
                        Err(error) => {
                            model.update(|m| {
                                m.on_transport_error(scope, error);
                            });
                        }
                    }
                }
                // EOF 无终态（断网/代理截断/后端提前关闭）：收束为 Error，
                // 避免 turn 永停 Streaming、scope 泄漏、部分答案丢失终态。
                model.update(|m| {
                    m.on_stream_ended(scope);
                });
            }
            Err(error) => {
                model.update(|m| {
                    m.on_transport_error(scope, error);
                });
            }
        }
        if !is_shared {
            spawn_refresh_sessions(model, token.clone(), None, ws_gen);
            spawn_backfill_message_ids(model, token);
        }
    });
}

/// 流式落终后回填当前会话的服务端消息 id：流协议只回传助手消息 id，
/// 「编辑并重发」入口要求用户消息持有持久化 id——不发这个回填请求，
/// 本会话内刚发送的用户消息永远等不到编辑入口。
fn spawn_backfill_message_ids(model: RwSignal<ChatCanvasModel>, token: Option<String>) {
    let Some(token) = token.filter(|value| !value.is_empty()) else {
        return;
    };
    let Some(session_id) = model.with(|m| m.manager().active.session_id.clone()) else {
        return;
    };
    let epoch = model.with(|m| m.manager().conversation_epoch);
    leptos::task::spawn_local(async move {
        let client = BrowserRestClient::new(&poc_api_base(), Some(token));
        if let Ok(list) = client.list_messages(&session_id).await {
            model.update(|m| {
                m.backfill_message_ids(&session_id, epoch, &list.messages);
            });
        }
    });
}

fn spawn_refresh_sessions(
    model: RwSignal<ChatCanvasModel>,
    token: Option<String>,
    report: Option<(RwSignal<Option<String>>, RwSignal<bool>)>,
    workspaces_gen: Option<RwSignal<u64>>,
) {
    let Some(token) = token.filter(|value| !value.is_empty()) else {
        return;
    };
    if let Some((_, loading)) = report {
        loading.set(true);
    }
    leptos::task::spawn_local(async move {
        let client = BrowserRestClient::new(&poc_api_base(), Some(token));
        match client.list_sessions().await {
            Ok(list) => {
                model.update(|m| m.replace_session_list(list.sessions));
                if let Some(gen_signal) = workspaces_gen {
                    gen_signal.update(|n| *n += 1);
                }
                if let Some((error, loading)) = report {
                    error.set(None);
                    loading.set(false);
                }
            }
            Err(err) => {
                if let Some((error, loading)) = report {
                    error.set(Some(crate::i18n::tf_now(
                        "chat.loadSessionFailed",
                        &[("error", &crate::errors::describe_transport(&err))],
                    )));
                    loading.set(false);
                }
            }
        }
    });
}

fn spawn_load_history(
    model: RwSignal<ChatCanvasModel>,
    session_id: String,
    epoch: u64,
    token: String,
    history_error: RwSignal<Option<String>>,
    history_loading: RwSignal<bool>,
    history_load_gen: RwSignal<u64>,
) {
    let load_gen = history_load_gen.get_untracked() + 1;
    history_load_gen.set(load_gen);
    history_loading.set(true);
    history_error.set(None);
    leptos::task::spawn_local(async move {
        let client = BrowserRestClient::new(&poc_api_base(), Some(token));
        let session = client.get_session(&session_id).await.ok();
        let result = client.list_messages(&session_id).await;
        if history_load_gen.try_get_untracked() != Some(load_gen) {
            return;
        }
        history_loading.set(false);
        match result {
            Ok(list) => {
                let applied = model.write().apply_history(
                    &session_id,
                    epoch,
                    session,
                    messages_from_wire(&list.messages),
                );
                if applied {
                    history_error.set(None);
                } else {
                    // 正常拒绝（用户已切走/新一轮加载在途）不需要打扰用户；
                    // 留一条可诊断日志，便于追查「空白转录」类反馈。
                    leptos::logging::warn!(
                        "chat history dropped by apply_history guard: session_id={session_id} epoch={epoch}"
                    );
                }
            }
            Err(error) => {
                history_error.set(Some(crate::i18n::tf_now(
                    "chat.loadSessionFailed",
                    &[("error", &error.to_string())],
                )));
            }
        }
    });
}

/// 服务端 session id 落地后把地址更新为 /chat/:sessionId（replace，不重置流）。
/// 地址与当前会话一致时是本函数自己引发的回显，不再导航。
fn maybe_navigate_to_session(
    model: RwSignal<ChatCanvasModel>,
    navigate: &(impl Fn(&str, NavigateOptions) + Clone),
) {
    let (session_id, workspace_id) = model.with_untracked(|m| {
        (
            m.manager().active.session_id.clone(),
            m.manager().active.workspace_id.clone(),
        )
    });
    let Some(session_id) = session_id else {
        return;
    };
    let target = if let Some(ws_id) = workspace_id {
        format!("/chat/p/{ws_id}/{session_id}")
    } else {
        format!("/chat/{session_id}")
    };
    if current_path_and_query().as_deref() == Some(target.as_str()) {
        return;
    }
    navigate(
        &target,
        NavigateOptions {
            replace: true,
            scroll: false,
            ..Default::default()
        },
    );
}

#[cfg(target_arch = "wasm32")]
fn current_path_and_query() -> Option<String> {
    let loc = web_sys::window()?.location();
    let path = loc.pathname().ok()?;
    let search = loc.search().ok().unwrap_or_default();
    Some(format!("{path}{search}"))
}

#[cfg(not(target_arch = "wasm32"))]
fn current_path_and_query() -> Option<String> {
    None
}


