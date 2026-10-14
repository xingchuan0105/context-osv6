use crate::api_base::poc_api_base;
use crate::components::icons::{Icon, IconView};
use crate::components::notes::NoteEditor;
use crate::components::ui::{AppDialog, CosButton, CosButtonKind, CosButtonSize, CosIconButton, CosMenuItem, SidePanel, Toaster};
use crate::i18n::{t_now, use_i18n};
use contracts::documents::Document;
use contracts::workspaces::{SourceGroup, Workspace, WorkspaceNote};
use leptos::prelude::*;
use leptos_router::hooks::{query_signal, use_navigate};
use leptos_router::NavigateOptions;
use std::collections::HashSet;
#[cfg(target_arch = "wasm32")]
use futures_util::StreamExt;
use web_sdk::{BrowserRestClient, SESSION_FILE_ACCEPT};

/// 项目（知识库）上下文的全部领域信号：资料/笔记/面板/上传/预览。
/// 信号都是 Copy 的 `RwSignal`，store 本体 Copy，可直接作为 prop 传递。
#[derive(Clone, Copy)]
pub struct ProjectStore {
    pub current: RwSignal<Option<Workspace>>,
    pub documents: RwSignal<Vec<Document>>,
    pub notes: RwSignal<Vec<WorkspaceNote>>,
    pub selected_docs: RwSignal<HashSet<String>>,
    pub active_tab: RwSignal<&'static str>, // "sources" | "notes"
    pub panel_open: RwSignal<bool>,
    pub busy: RwSignal<bool>,
    pub loading: RwSignal<bool>,
    pub load_error: RwSignal<Option<String>>,
    pub action_error: RwSignal<Option<String>>,
    pub refresh_gen: RwSignal<u64>,
    pub new_note_title: RwSignal<String>,
    pub new_note_content: RwSignal<String>,
    pub is_creating_note: RwSignal<bool>,
    pub editing_note_id: RwSignal<Option<String>>,
    pub show_upload: RwSignal<bool>,
    pub url_input_open: RwSignal<bool>,
    pub source_url: RwSignal<String>,
    pub preview: RwSignal<Option<String>>,
    pub preview_error: RwSignal<Option<String>>,
    pub preview_loading: RwSignal<bool>,
    pub preview_refresh: RwSignal<u64>,
    pub knowledge_scope: Signal<Vec<String>>,
    pub selected_scope: Signal<Vec<String>>,
    /// 持久化的主题分组（空 = 平铺列表）。按 doc id 键控，渲染侧过滤失效 id。
    pub source_groups: RwSignal<Vec<SourceGroup>>,
    /// 主题分组 LLM 调用进行中（复用 busy 以外的独立锁：调用长，不应锁死行内操作）。
    pub grouping: RwSignal<bool>,
    /// 折叠中的组名集合；组头 chevron 切换。
    pub collapsed_groups: RwSignal<HashSet<String>>,
    /// 行内 ⋮ 菜单当前打开的文档 id（同一时间至多一个）。
    pub doc_menu_for: RwSignal<Option<String>>,
    /// 重命名弹窗目标文档 id + 输入框草稿。
    pub rename_for: RwSignal<Option<String>>,
    pub rename_value: RwSignal<String>,
}

impl ProjectStore {
    pub fn new() -> Self {
        let documents = RwSignal::new(Vec::<Document>::new());
        let selected_docs = RwSignal::new(HashSet::<String>::new());
        Self {
            current: RwSignal::new(None),
            documents,
            notes: RwSignal::new(Vec::new()),
            selected_docs,
            active_tab: RwSignal::new("sources"),
            panel_open: RwSignal::new(false),
            busy: RwSignal::new(false),
            loading: RwSignal::new(true),
            load_error: RwSignal::new(None),
            action_error: RwSignal::new(None),
            refresh_gen: RwSignal::new(0),
            new_note_title: RwSignal::new(String::new()),
            new_note_content: RwSignal::new(String::new()),
            is_creating_note: RwSignal::new(false),
            editing_note_id: RwSignal::new(None),
            show_upload: RwSignal::new(false),
            url_input_open: RwSignal::new(false),
            source_url: RwSignal::new(String::new()),
            preview: RwSignal::new(None),
            preview_error: RwSignal::new(None),
            preview_loading: RwSignal::new(false),
            preview_refresh: RwSignal::new(0),
            source_groups: RwSignal::new(Vec::new()),
            grouping: RwSignal::new(false),
            collapsed_groups: RwSignal::new(HashSet::new()),
            doc_menu_for: RwSignal::new(None),
            rename_for: RwSignal::new(None),
            rename_value: RwSignal::new(String::new()),
            knowledge_scope: Signal::derive(move || {
                documents
                    .get()
                    .into_iter()
                    .filter(|doc| doc.status == "completed")
                    .map(|doc| doc.id)
                    .collect::<Vec<_>>()
            }),
            selected_scope: Signal::derive(move || {
                let mut ids: Vec<_> = selected_docs.get().into_iter().collect();
                ids.sort();
                ids
            }),
        }
    }
}

impl Default for ProjectStore {
    fn default() -> Self {
        Self::new()
    }
}

/// 资料状态终态集（与后端 `is_terminal_status` 对齐；deleting 为过渡态）。
fn is_terminal_doc_status(status: &str) -> bool {
    matches!(status, "completed" | "failed" | "upload_invalid" | "deleted")
}

fn current_token(token: RwSignal<String>) -> String {
    if token.get_untracked().is_empty() {
        web_sdk::read_browser_auth().map(|a| a.token).unwrap_or_default()
    } else {
        token.get_untracked()
    }
}

fn run_project_action(
    workspace_id: Signal<String>,
    store: ProjectStore,
    task: impl std::future::Future<Output = Result<(), web_sdk::TransportError>> + 'static,
    success: Callback<()>,
) {
    if store.busy.get_untracked() {
        return;
    }
    let wid = workspace_id.get_untracked();
    let generation = store.refresh_gen.get_untracked();
    store.busy.set(true);
    store.action_error.set(None);
    leptos::task::spawn_local(async move {
        let result = task.await;
        // busy 复位与 stale-guard 解耦：结果可丢弃，锁必须释放。
        if workspace_id.try_get_untracked().as_deref() == Some(wid.as_str()) {
            store.busy.set(false);
        }
        if workspace_id.try_get_untracked().as_deref() != Some(wid.as_str())
            || store.refresh_gen.try_get_untracked() != Some(generation)
        {
            return;
        }
        match result {
            Ok(()) => {
                success.run(());
                store.refresh_gen.update(|n| *n += 1);
            }
            Err(err) => store.action_error.set(Some(crate::errors::describe_transport(&err))),
        }
    });
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn upload_workspace_file(
    token: RwSignal<String>,
    workspace_id: Signal<String>,
    file: web_sys::File,
    toaster: Toaster,
    store: ProjectStore,
) {
    let tok = current_token(token);
    let wid = workspace_id.get_untracked();
    run_project_action(
        workspace_id,
        store,
        async move {
            let client = BrowserRestClient::new(&poc_api_base(), Some(tok));
            let mime = if file.type_().is_empty() {
                "application/octet-stream".to_string()
            } else {
                file.type_()
            };
            let buffer = wasm_bindgen_futures::JsFuture::from(file.array_buffer())
                .await
                .map_err(|_| web_sdk::TransportError::Unavailable(t_now("workbench.readFailed")))?;
            let bytes = js_sys::Uint8Array::new(&buffer).to_vec();
            let upload = client
                .create_workspace_document_upload(&wid, &file.name(), file.size() as u64, &mime)
                .await?;
            client.put_upload_bytes(&upload.upload_url, &bytes, &mime).await?;
            client.complete_upload(&upload.document_id).await
        },
        Callback::new(move |_| {
            toaster.push(t_now("workbench.uploaded"));
            store.show_upload.set(false);
        }),
    );
}

/// 项目知识库右侧面板：内容源管理 + 笔记管理。
/// 由 chat 壳在项目上下文（`/chat/p/:id`）内挂载；`/dashboard/:id` 已并入。
#[component]
pub fn ProjectPanel(store: ProjectStore, workspace_id: Signal<String>) -> impl IntoView {
    let token = expect_context::<RwSignal<String>>();
    let toaster = expect_context::<Toaster>();
    let i18n = use_i18n();
    let file_input = NodeRef::<leptos::html::Input>::new();
    let (source_query, set_source_query) = query_signal::<String>("source");
    // 面板关闭统一写 ?panel=closed（参数是唯一事实源），不再回写本地信号。
    let (_, set_panel_param) = query_signal::<String>("panel");
    let previous_workspace = RwSignal::new(String::new());

    // 项目切换 → 重置本地态并按 generation 加载资料与笔记。
    Effect::new(move |_| {
        let wid = workspace_id.get();
        if wid.is_empty() {
            return;
        }
        let tok = current_token(token);
        if tok.is_empty() {
            store.loading.set(false);
            store.load_error.set(Some(i18n.t("pricing.loginRequired")));
            return;
        }
        if previous_workspace.get_untracked() != wid {
            store.refresh_gen.update(|n| *n += 1);
            previous_workspace.set(wid.clone());
            store.current.set(None);
            store.documents.set(Vec::new());
            store.notes.set(Vec::new());
            store.selected_docs.set(Default::default());
            store.busy.set(false);
            store.action_error.set(None);
            store.show_upload.set(false);
            store.url_input_open.set(false);
            store.editing_note_id.set(None);
            store.source_groups.set(Vec::new());
            store.collapsed_groups.set(Default::default());
            store.doc_menu_for.set(None);
            store.rename_for.set(None);
            store.grouping.set(false);
            store.active_tab.set("sources");
            let (title, content) = crate::components::notes::draft::read(&wid);
            store.is_creating_note.set(!title.is_empty() || !content.is_empty());
            store.new_note_title.set(title);
            store.new_note_content.set(content);
        }
        let generation = store.refresh_gen.get();
        store.loading.set(true);
        store.load_error.set(None);
        leptos::task::spawn_local(async move {
            let client = BrowserRestClient::new(&poc_api_base(), Some(tok));
            let result = async {
                let workspace = client.get_workspace(&wid).await?.workspace;
                let docs = client.list_workspace_documents(&wid).await?.documents;
                let ws_notes = client.list_workspace_notes(&wid).await?.notes;
                Ok::<_, web_sdk::TransportError>((workspace, docs, ws_notes))
            }
            .await;
            // 分组独立取：失败只意味着回到平铺，不拖累主列表。
            let groups = client
                .workspace_source_groups(&wid)
                .await
                .map(|resp| resp.groups)
                .unwrap_or_default();
            if workspace_id.try_get_untracked().as_deref() != Some(wid.as_str())
                || store.refresh_gen.try_get_untracked() != Some(generation)
            {
                return;
            }
            match result {
                Ok((workspace, docs, ws_notes)) => {
                    store.selected_docs.update(|ids| {
                        ids.retain(|id| {
                            docs.iter().any(|doc| &doc.id == id && doc.status == "completed")
                        })
                    });
                    store.current.set(Some(workspace));
                    store.documents.set(docs);
                    store.notes.set(ws_notes);
                    store.source_groups.set(groups);
                }
                Err(err) => store.load_error.set(Some(crate::errors::describe_transport(&err))),
            }
            store.loading.set(false);
        });
    });

    // 笔记草稿持久化 + 离开确认。
    Effect::new(move |_| {
        let wid = workspace_id.get();
        let title = store.new_note_title.get();
        let content = store.new_note_content.get();
        if !wid.is_empty() && previous_workspace.get() == wid {
            crate::components::notes::draft::save(&wid, &title, &content);
        }
    });
    let pending_nav = crate::components::notes::draft::guard(
        workspace_id,
        Signal::derive(move || {
            !store.new_note_title.get().is_empty() || !store.new_note_content.get().is_empty()
        }),
    );

    // 资料状态推送（D2）：每篇非终态资料一条 SSE 订阅（/status/stream），
    // 事件直接写回对应文档；订阅失败或断流时 sse_ok=false → 下方轮询兜底。
    let sse_ok = RwSignal::new(true);
    #[cfg(target_arch = "wasm32")]
    let sse_tasks: RwSignal<std::collections::HashMap<String, web_sdk::Cancellation>> =
        RwSignal::new(std::collections::HashMap::new());
    #[cfg(target_arch = "wasm32")]
    let sse_workspace = RwSignal::new(String::new());
    Effect::new(move |_| {
        let wid = workspace_id.get();
        if wid.is_empty() {
            return;
        }
        let docs = store.documents.get();
        #[cfg(target_arch = "wasm32")]
        {
            let switch = sse_workspace.get_untracked() != wid;
            if switch {
                sse_workspace.set(wid.clone());
                sse_ok.set(true);
            }
            let active: HashSet<String> = docs
                .iter()
                .filter(|doc| !is_terminal_doc_status(&doc.status))
                .map(|doc| doc.id.clone())
                .collect();
            let mut stale = Vec::new();
            sse_tasks.update(|map| {
                let stale_ids: Vec<String> = map
                    .keys()
                    .filter(|id| switch || !active.contains(*id))
                    .cloned()
                    .collect();
                for id in stale_ids {
                    if let Some(cancel) = map.remove(&id) {
                        stale.push(cancel);
                    }
                }
            });
            for cancel in stale {
                cancel.cancel();
            }
            for id in active {
                if sse_tasks.with(|map| map.contains_key(&id)) {
                    continue;
                }
                let cancellation = web_sdk::Cancellation::new();
                sse_tasks.update(|map| {
                    map.insert(id.clone(), cancellation.clone());
                });
                let tok = current_token(token);
                let base = poc_api_base();
                leptos::task::spawn_local({
                    let cancel = cancellation.clone();
                    async move {
                        let mut terminal_seen = false;
                        match web_sdk::open_document_status_stream(
                            &base,
                            Some(tok),
                            &id,
                            cancel.clone(),
                        )
                        .await
                        {
                            Ok(stream) => {
                                futures_util::pin_mut!(stream);
                                while let Some(item) = stream.next().await {
                                    match item {
                                        Ok(event) => {
                                            terminal_seen = is_terminal_doc_status(&event.status);
                                            store.documents.update(|docs| {
                                                if let Some(doc) = docs
                                                    .iter_mut()
                                                    .find(|d| d.id == event.document_id)
                                                {
                                                    doc.status = event.status.clone();
                                                    doc.pipeline_stage =
                                                        event.pipeline_stage.clone();
                                                    doc.pipeline_done = event.pipeline_done;
                                                    doc.pipeline_total = event.pipeline_total;
                                                }
                                            });
                                        }
                                        Err(web_sdk::TransportError::Cancelled) => break,
                                        Err(_) => {
                                            sse_ok.set(false);
                                            break;
                                        }
                                    }
                                }
                            }
                            Err(web_sdk::TransportError::Cancelled) => {}
                            Err(_) => sse_ok.set(false),
                        }
                        sse_tasks.update(|map| {
                            map.remove(&id);
                        });
                        // 流提前结束而文档仍非终态（服务端断流等）→ 交回轮询。
                        if !terminal_seen && !cancel.is_cancelled() {
                            let still_active = store.documents.with(|docs| {
                                docs.iter()
                                    .any(|d| d.id == id && !is_terminal_doc_status(&d.status))
                            });
                            if still_active {
                                sse_ok.set(false);
                            }
                        }
                    }
                });
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = docs;
    });

    // 降级轮询（5s，空闲时）：仅在 SSE 不可用时接管。
    Effect::new(move |_| {
        let processing = store
            .documents
            .with(|docs| docs.iter().any(|doc| !is_terminal_doc_status(&doc.status)));
        let fallback = !sse_ok.get();
        #[cfg(target_arch = "wasm32")]
        if processing && fallback {
            if let Ok(handle) = set_interval_with_handle(
                move || {
                    if !store.busy.get_untracked() && !store.loading.get_untracked() {
                        store.refresh_gen.update(|n| *n += 1);
                    }
                },
                std::time::Duration::from_secs(5),
            ) {
                on_cleanup(move || handle.clear());
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = (processing, fallback);
    });

    // 资料预览（?source= 深链）。
    Effect::new(move |_| {
        let wid = workspace_id.get();
        let source = source_query.get();
        let generation = store.preview_refresh.get();
        let docs = store.documents.get();
        if store.loading.get() {
            return;
        }
        store.preview.set(None);
        store.preview_error.set(None);
        store.preview_loading.set(false);
        let Some(id) = source else { return };
        let Some(doc) = docs.iter().find(|doc| doc.id == id) else {
            store
                .preview_error
                .set(Some(i18n.t("workbench.sourceUnavailable")));
            return;
        };
        // 非终态资料尚无正文——不发请求，按状态给提示。
        if !is_terminal_doc_status(&doc.status) {
            store
                .preview_error
                .set(Some(i18n.t("workbench.previewProcessing")));
            return;
        }
        if doc.status != "completed" {
            store
                .preview_error
                .set(Some(i18n.t("workbench.previewEmpty")));
            return;
        }
        store.preview_loading.set(true);
        let tok = current_token(token);
        leptos::task::spawn_local(async move {
            let result = BrowserRestClient::new(&poc_api_base(), Some(tok))
                .get_document_content(&id)
                .await;
            if workspace_id.try_get_untracked().as_deref() != Some(wid.as_str())
                || source_query.try_get_untracked().flatten().as_deref() != Some(id.as_str())
                || store.preview_refresh.try_get_untracked() != Some(generation)
            {
                return;
            }
            match result {
                Ok(data) if !data.content.is_empty() => {
                    store.preview.set(Some(data.content));
                }
                Ok(_) => {
                    store.preview_error.set(Some(t_now("workbench.previewEmpty")));
                }
                Err(err) => store.preview_error.set(Some(crate::errors::describe_transport(&err))),
            }
            store.preview_loading.set(false);
        });
    });

    let on_delete_doc = move |doc_id: String| {
        let tok = current_token(token);
        run_project_action(
            workspace_id,
            store,
            async move {
                BrowserRestClient::new(&poc_api_base(), Some(tok))
                    .delete_document(&doc_id)
                    .await
            },
            Callback::new(move |_| ()),
        );
    };

    // 行内 ⋮ 菜单 → 重命名：PUT /documents/{id}，成功后 refresh_gen 触发列表重取。
    let on_rename_doc = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let name = store.rename_value.get_untracked().trim().to_string();
        let Some(doc_id) = store.rename_for.get_untracked() else {
            return;
        };
        if name.is_empty() {
            return;
        }
        let tok = current_token(token);
        run_project_action(
            workspace_id,
            store,
            async move {
                BrowserRestClient::new(&poc_api_base(), Some(tok))
                    .rename_document(&doc_id, &name)
                    .await
                    .map(|_| ())
            },
            Callback::new(move |_| {
                store.rename_for.set(None);
            }),
        );
    };

    // 主题分组：POST 走 quick-chat（Jev 标签），独立 grouping 锁不锁死行内操作。
    let on_group_sources = move |_| {
        let wid = workspace_id.get_untracked();
        let tok = current_token(token);
        if wid.is_empty() || store.grouping.get_untracked() {
            return;
        }
        store.grouping.set(true);
        store.action_error.set(None);
        leptos::task::spawn_local(async move {
            let result = BrowserRestClient::new(&poc_api_base(), Some(tok))
                .group_workspace_sources(&wid)
                .await;
            if workspace_id.try_get_untracked().as_deref() != Some(wid.as_str()) {
                store.grouping.set(false);
                return;
            }
            match result {
                Ok(resp) => {
                    store.source_groups.set(resp.groups);
                    store.collapsed_groups.set(Default::default());
                }
                Err(err) => {
                    store.action_error.set(Some(crate::errors::describe_transport(&err)))
                }
            }
            store.grouping.set(false);
        });
    };

    let on_clear_groups = move |_| {
        let wid = workspace_id.get_untracked();
        let tok = current_token(token);
        if wid.is_empty() || store.grouping.get_untracked() {
            return;
        }
        store.grouping.set(true);
        store.action_error.set(None);
        leptos::task::spawn_local(async move {
            let result = BrowserRestClient::new(&poc_api_base(), Some(tok))
                .clear_workspace_source_groups(&wid)
                .await;
            if workspace_id.try_get_untracked().as_deref() != Some(wid.as_str()) {
                store.grouping.set(false);
                return;
            }
            match result {
                Ok(()) => {
                    store.source_groups.set(Vec::new());
                    store.collapsed_groups.set(Default::default());
                }
                Err(err) => {
                    store.action_error.set(Some(crate::errors::describe_transport(&err)))
                }
            }
            store.grouping.set(false);
        });
    };

    let open_rename = move |doc_id: String, name: String| {
        store.doc_menu_for.set(None);
        store.rename_value.set(name);
        store.rename_for.set(Some(doc_id));
    };

    // 行渲染闭包：平铺列表与分组子列表共用同一行结构。
    // （⋮ 菜单/勾选/预览语义一致，差别只在父容器。）
    let render_doc_row = move |doc: Document| {
        let select_id = doc.id.clone();
        let checked_id = doc.id.clone();
        let preview_id = doc.id.clone();
        let menu_esc_id = doc.id.clone();
        let menu_aria_id = doc.id.clone();
        let menu_toggle_id = doc.id.clone();
        let menu_show_id = doc.id.clone();
        let rename_id = doc.id.clone();
        let del_id = doc.id.clone();
        let name_aria = doc.file_name.clone();
        let rename_name = doc.file_name.clone();
        let status_key = match doc.status.as_str() {
            "completed" => "dashboardStatusReady",
            "failed" | "upload_invalid" => "dashboardStatusFailed",
            _ => "dashboardStatusProcessing",
        };
        // D1: while processing, prefer the reported
        // pipeline stage + inner progress over the
        // generic "处理中" label.
        let stage_key = match doc.pipeline_stage.as_deref() {
            Some("parse_validate") => Some("docStage.parseValidate"),
            Some("ir_project") => Some("docStage.irProject"),
            Some("materialize") => Some("docStage.materialize"),
            Some("index") => Some("docStage.index"),
            Some("facet_compile") => Some("docStage.facetCompile"),
            _ => None,
        };
        let progress = match (doc.pipeline_done, doc.pipeline_total) {
            (Some(done), Some(total)) if total > 0 => Some(format!("{done}/{total}")),
            _ => None,
        };
        let processing = doc.status == "processing";
        let selectable = doc.status == "completed";
        // Callback 提升到行体：Copy 语义可安全进 <Show> children（Fn 环境），
        // 内联 move 闭包会把 id 吃掉把外层降成 FnOnce。
        let on_menu_click = Callback::new(move |_| {
            store.doc_menu_for.update(|cur| {
                *cur = if cur.as_deref() == Some(menu_toggle_id.as_str()) {
                    None
                } else {
                    Some(menu_toggle_id.clone())
                };
            });
        });
        let on_menu_dismiss = Callback::new(move |_| store.doc_menu_for.set(None));
        let on_rename_click = Callback::new(move |_| {
            open_rename(rename_id.clone(), rename_name.clone());
        });
        let on_delete_click = Callback::new(move |_| {
            store.doc_menu_for.set(None);
            on_delete_doc(del_id.clone());
        });
        let menu_open = Signal::derive(move || {
            store.doc_menu_for.get().as_deref() == Some(menu_show_id.as_str())
        });
        view! {
            <li class="rail-doc-item" data-testid="workspace-doc-item" data-status=doc.status.clone()>
                <span class="rail-doc-icon" aria-hidden="true"><IconView kind=Icon::File size=15/></span>
                <div class="rail-doc-info">
                    <button type="button" class="rail-doc-name" data-testid="preview-doc"
                        on:click=move |_| set_source_query.set(Some(preview_id.clone()))>
                        {doc.file_name}
                    </button>
                    <span class="rail-doc-status">{move || {
                        let base = match stage_key {
                            Some(key) if processing => i18n.t(key),
                            _ => i18n.t(status_key),
                        };
                        match &progress {
                            Some(p) if processing => format!("{base} {p}"),
                            _ => base,
                        }
                    }}</span>
                </div>
                <div class="cos-row-actions rail-doc-actions"
                    on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                        if ev.key() == "Escape"
                            && store.doc_menu_for.get_untracked().as_deref() == Some(menu_esc_id.as_str())
                        {
                            ev.prevent_default();
                            ev.stop_propagation();
                            store.doc_menu_for.set(None);
                        }
                    }>
                    <CosIconButton icon=Icon::DotsVertical test_id="doc-menu-btn"
                        aria_label=move || i18n.t("workbench.sourceActions")
                        aria_expanded=Signal::derive(move || {
                            store.doc_menu_for.get().as_deref() == Some(menu_aria_id.as_str())
                        })
                        on_click=on_menu_click/>
                    {move || {
                        menu_open.get().then(|| {
                            view! {
                                <button
                                    type="button"
                                    class="app-menu-dismiss"
                                    tabindex="-1"
                                    aria-label=move || i18n.t("commonMenuClose")
                                    on:click=move |_| on_menu_dismiss.run(())
                                />
                                <div class="rail-doc-menu" role="menu" data-testid="doc-menu">
                                    <CosMenuItem icon=Icon::Pencil test_id="rename-doc-btn" on_click=on_rename_click>
                                        {move || i18n.t("workbench.renameSource")}
                                    </CosMenuItem>
                                    <CosMenuItem icon=Icon::Trash test_id="delete-doc-btn" on_click=on_delete_click>
                                        {move || i18n.t("workbench.removeSource")}
                                    </CosMenuItem>
                                </div>
                            }
                        })
                    }}
                </div>
                <label class="rail-doc-select">
                    <input
                        type="checkbox"
                        aria-label=move || i18n.tf("workbench.selectDoc", &[("name", &name_aria)])
                        data-testid="doc-select"
                        disabled=!selectable
                        prop:checked=move || store.selected_docs.get().contains(&checked_id)
                        on:change=move |_| {
                            store.selected_docs.update(|set| {
                                if !set.insert(select_id.clone()) {
                                    set.remove(&select_id);
                                }
                            });
                        }
                    />
                </label>
            </li>
        }
    };

    let on_save_note = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let title = store.new_note_title.get().trim().to_string();
        let content = store.new_note_content.get().trim().to_string();
        if title.is_empty() {
            return;
        }
        let wid = workspace_id.get_untracked();
        let tok = current_token(token);
        if wid.is_empty() || tok.is_empty() {
            return;
        }
        let note_id = store.editing_note_id.get_untracked();
        run_project_action(
            workspace_id,
            store,
            async move {
                let client = BrowserRestClient::new(&poc_api_base(), Some(tok));
                match note_id {
                    Some(id) => client
                        .update_workspace_note(&wid, &id, &title, &content)
                        .await
                        .map(|_| ()),
                    None => client
                        .create_workspace_note(&wid, &title, &content)
                        .await
                        .map(|_| ()),
                }
            },
            Callback::new(move |_| {
                store.new_note_title.set(String::new());
                store.new_note_content.set(String::new());
                store.is_creating_note.set(false);
                store.editing_note_id.set(None);
            }),
        );
    };

    let on_delete_note = move |note_id: String| {
        let wid = workspace_id.get_untracked();
        let tok = current_token(token);
        if wid.is_empty() || tok.is_empty() {
            return;
        }
        run_project_action(
            workspace_id,
            store,
            async move {
                BrowserRestClient::new(&poc_api_base(), Some(tok))
                    .delete_workspace_note(&wid, &note_id)
                    .await
            },
            Callback::new(move |_| ()),
        );
    };

    view! {
        <p role="status" hidden=move || !store.loading.get()>{move || i18n.t("common.loading")}</p>
        <SidePanel
            open=store.panel_open
            on_close=Callback::new(move |_| set_panel_param.set(Some("closed".to_string())))
            title=Signal::derive(move || {
                i18n.t(if store.active_tab.get() == "notes" { "workbench.notesTab" } else { "workbench.sourcesTab" })
            })
        >
            <div class="rail-tabs" role="tablist">
                <button
                    type="button"
                    role="tab"
                    aria-selected=move || (store.active_tab.get() == "sources").to_string()
                    class=move || if store.active_tab.get() == "sources" { "rail-tab is-active" } else { "rail-tab" }
                    data-testid="tab-sources"
                    on:click=move |_| store.active_tab.set("sources")
                >
                    {move || i18n.t("workbench.sourcesTab")}
                </button>
                <button
                    type="button"
                    role="tab"
                    aria-selected=move || (store.active_tab.get() == "notes").to_string()
                    class=move || if store.active_tab.get() == "notes" { "rail-tab is-active" } else { "rail-tab" }
                    data-testid="tab-notes"
                    on:click=move |_| store.active_tab.set("notes")
                >
                    {move || i18n.t("workbench.notesTab")}
                </button>
            </div>
            <div class="rail-content">
                {move || store.action_error.get().map(|message| view! {
                    <p role="alert" class="chat-error" data-testid="project-action-error">{message}</p>
                })}
                <Show when=move || store.active_tab.get() == "sources">
                    <section class="rail-section" data-testid="sources-section">
                        <CosButton kind=CosButtonKind::Primary block=true icon=Icon::Plus test_id="workspace-add-source"
                            on_click=Callback::new(move |_| { store.url_input_open.set(false); store.show_upload.set(true); })>
                            {move || i18n.t("workbench.addSource")}
                        </CosButton>
                        <div class="rail-section-header rail-section-header--selectable">
                            <span class="rail-section-count">
                                {move || {
                                    let count = store.documents.get().len().to_string();
                                    i18n.tf("workbench.docCount", &[("count", count.as_str())])
                                }}
                            </span>
                            <span class="rail-head-actions">
                                <CosIconButton icon=Icon::Layers test_id="group-sources-btn"
                                    loading=move || store.grouping.get()
                                    disabled=move || store.knowledge_scope.get().is_empty()
                                    aria_label=move || i18n.t(if store.source_groups.get().is_empty() {
                                        "workbench.groupByTopic"
                                    } else {
                                        "workbench.regroup"
                                    })
                                    on_click=Callback::new(move |_| on_group_sources(()))/>
                                <Show when=move || !store.source_groups.get().is_empty()>
                                    <CosIconButton icon=Icon::Close test_id="ungroup-sources-btn"
                                        aria_label=move || i18n.t("workbench.ungroup")
                                        on_click=Callback::new(move |_| on_clear_groups(()))/>
                                </Show>
                            </span>
                            <label class="rail-doc-select rail-doc-select-all">
                                <span class="rail-select-all-label">{move || i18n.t("workspaceRightRail.selectAllAction")}</span>
                                <input
                                    type="checkbox"
                                    aria-label=move || i18n.t("workspaceRightRail.selectAllAction")
                                    data-testid="doc-select-all"
                                    disabled=move || store.knowledge_scope.get().is_empty()
                                    prop:checked=move || {
                                        let scope = store.knowledge_scope.get();
                                        let selected = store.selected_docs.get();
                                        !scope.is_empty() && scope.iter().all(|id| selected.contains(id))
                                    }
                                    prop:indeterminate=move || {
                                        let scope = store.knowledge_scope.get();
                                        let selected = store.selected_docs.get();
                                        scope.iter().any(|id| selected.contains(id))
                                            && !scope.iter().all(|id| selected.contains(id))
                                    }
                                    on:change=move |_| {
                                        let scope_ids = store.knowledge_scope.get_untracked();
                                        store.selected_docs.update(|set| {
                                            if !scope_ids.is_empty()
                                                && scope_ids.iter().all(|id| set.contains(id))
                                            {
                                                set.clear();
                                            } else {
                                                // 全选同时清掉已失效 id（删除/重灌期间勾选残留）
                                                *set = scope_ids.iter().cloned().collect();
                                            }
                                        });
                                    }
                                />
                            </label>
                        </div>
                        <p class="page-status-empty" data-testid="sources-empty"
                            hidden=move || store.loading.get() || store.load_error.get().is_some() || !store.documents.get().is_empty()>
                            {move || i18n.t("workbench.sourcesEmpty")}
                        </p>
                        <div class="chat-session-error" hidden=move || store.load_error.get().is_none() data-testid="workbench-load-error">
                            <p role="alert" class="chat-error">{move || store.load_error.get()}</p>
                            <CosButton size=CosButtonSize::Sm on_click=Callback::new(move |_| store.refresh_gen.update(|n| *n += 1))>
                                {move || i18n.t("common.retry")}
                            </CosButton>
                        </div>
                        <Show
                            when=move || !store.source_groups.get().is_empty()
                            fallback=move || {
                                view! {
                                    <ul class="rail-doc-list">
                                        <For
                                            each=move || store.documents.get()
                                            key=|doc| (doc.id.clone(), doc.status.clone(), doc.file_name.clone())
                                            children=render_doc_row
                                        />
                                    </ul>
                                }
                            }
                        >
                            <ul class="rail-doc-groups">
                                <For
                                    each=move || store.source_groups.get()
                                    key=|group| group.label.clone()
                                    children=move |group| {
                                        let label = group.label.clone();
                                        let toggle_key = group.label.clone();
                                        let aria_key = group.label.clone();
                                        let check_aria = group.label.clone();
                                        let member_set: HashSet<String> =
                                            group.doc_ids.iter().cloned().collect();
                                        // 派生 Signal（Copy）喂多个属性绑定；
                                        // 失效 id 按 documents 实况过滤。
                                        let resolved = Signal::derive(move || {
                                            store
                                                .documents
                                                .get()
                                                .into_iter()
                                                .filter(|d| member_set.contains(&d.id))
                                                .collect::<Vec<_>>()
                                        });
                                        let completed_ids = Signal::derive(move || {
                                            resolved
                                                .get()
                                                .into_iter()
                                                .filter(|d| d.status == "completed")
                                                .map(|d| d.id)
                                                .collect::<Vec<_>>()
                                        });
                                        let collapsed = Signal::derive(move || {
                                            store.collapsed_groups.get().contains(&toggle_key)
                                        });
                                        view! {
                                            <li class="rail-doc-group" data-testid="doc-group">
                                                <div class="rail-doc-group-head">
                                                    <button
                                                        type="button"
                                                        class="rail-doc-group-toggle"
                                                        data-testid="doc-group-toggle"
                                                        aria-expanded=move || (!collapsed.get()).to_string()
                                                        on:click=move |_| {
                                                            store.collapsed_groups.update(|set| {
                                                                if !set.remove(&aria_key) {
                                                                    set.insert(aria_key.clone());
                                                                }
                                                            });
                                                        }
                                                    >
                                                        {move || {
                                                            if collapsed.get() {
                                                                view! { <IconView kind=Icon::ChevronRight size=12 class="rail-doc-group-chevron"/> }
                                                                    .into_any()
                                                            } else {
                                                                view! { <IconView kind=Icon::ChevronDown size=12 class="rail-doc-group-chevron"/> }
                                                                    .into_any()
                                                            }
                                                        }}
                                                        <span class="rail-doc-group-label">{label.clone()}</span>
                                                        <span class="rail-doc-group-count">
                                                            {move || format!("({})", resolved.get().len())}
                                                        </span>
                                                    </button>
                                                    <label class="rail-doc-select rail-doc-group-select">
                                                        <input
                                                            type="checkbox"
                                                            aria-label=move || i18n.tf("workbench.selectGroup", &[("name", &check_aria)])
                                                            data-testid="doc-group-select"
                                                            disabled=move || completed_ids.get().is_empty()
                                                            prop:checked=move || {
                                                                let ids = completed_ids.get();
                                                                let selected = store.selected_docs.get();
                                                                !ids.is_empty()
                                                                    && ids.iter().all(|id| selected.contains(id))
                                                            }
                                                            prop:indeterminate=move || {
                                                                let ids = completed_ids.get();
                                                                let selected = store.selected_docs.get();
                                                                ids.iter().any(|id| selected.contains(id))
                                                                    && !ids.iter().all(|id| selected.contains(id))
                                                            }
                                                            on:change=move |_| {
                                                                let ids = completed_ids.get();
                                                                store.selected_docs.update(|set| {
                                                                    if !ids.is_empty()
                                                                        && ids.iter().all(|id| set.contains(id))
                                                                    {
                                                                        for id in &ids {
                                                                            set.remove(id);
                                                                        }
                                                                    } else {
                                                                        for id in ids {
                                                                            set.insert(id);
                                                                        }
                                                                    }
                                                                });
                                                            }
                                                        />
                                                    </label>
                                                </div>
                                                <ul class="rail-doc-list rail-doc-sublist" hidden=move || collapsed.get()>
                                                    <For
                                                        each=move || resolved.get()
                                                        key=|doc| (doc.id.clone(), doc.status.clone(), doc.file_name.clone())
                                                        children=render_doc_row
                                                    />
                                                </ul>
                                            </li>
                                        }
                                    }
                                />
                                // 分组后新入库/未纳入任何组的文档平铺尾随（可选中、可预览）。
                                <For
                                    each=move || {
                                        let grouped: HashSet<String> = store
                                            .source_groups
                                            .get()
                                            .into_iter()
                                            .flat_map(|g| g.doc_ids)
                                            .collect();
                                        store
                                            .documents
                                            .get()
                                            .into_iter()
                                            .filter(|d| !grouped.contains(&d.id))
                                            .collect::<Vec<_>>()
                                    }
                                    key=|doc| (doc.id.clone(), doc.status.clone(), doc.file_name.clone())
                                    children=render_doc_row
                                />
                            </ul>
                        </Show>
                    </section>
                </Show>
                <Show when=move || store.active_tab.get() == "notes">
                    <section class="rail-section" data-testid="notes-section">
                        <div class="rail-section-header">
                            <span class="rail-section-title">{move || i18n.t("workbench.notesTab")}</span>
                            <CosButton size=CosButtonSize::Sm test_id="btn-new-note"
                                on_click=Callback::new(move |_| {
                                    store.editing_note_id.set(None);
                                    store.is_creating_note.set(true);
                                })>
                                {move || i18n.t("workbench.newNote")}
                            </CosButton>
                        </div>
                        <ul class="rail-note-list">
                            <For
                                each=move || store.notes.get()
                                key=|note| (note.id.clone(), note.title.clone(), note.preview.clone())
                                children=move |note| {
                                    let note_id = note.id.clone();
                                    let edit_id = note.id.clone();
                                    let edit_title = note.title.clone();
                                    let edit_content = note.content.clone();
                                    view! {
                                        <li class="rail-note-item" data-testid="workspace-note-item">
                                            <div class="rail-note-info">
                                                <button type="button" class="rail-note-title" data-testid="edit-note"
                                                    on:click=move |_| {
                                                        store.editing_note_id.set(Some(edit_id.clone()));
                                                        store.new_note_title.set(edit_title.clone());
                                                        store.new_note_content.set(edit_content.clone());
                                                    }>
                                                    {note.title}
                                                </button>
                                                <p class="rail-note-preview">{note.preview}</p>
                                            </div>
                                            <span class="cos-row-actions">
                                                <CosButton size=CosButtonSize::Sm kind=CosButtonKind::Danger test_id="delete-note-btn" disabled=move || store.busy.get() on_click=Callback::new(move |_| on_delete_note(note_id.clone()))>
                                                    {move || i18n.t("dashboardActionDelete")}
                                                </CosButton>
                                            </span>
                                        </li>
                                    }
                                }
                            />
                        </ul>
                    </section>
                </Show>
            </div>
        </SidePanel>
        <AppDialog
            open=Signal::derive(move || source_query.get().is_some())
            title_key="workbench.previewTitle"
            test_id="source-preview"
            on_close=Callback::new(move |_| set_source_query.set(None))
        >
            <p role="status" hidden=move || !store.preview_loading.get()>{move || i18n.t("common.loading")}</p>
            <p role="alert">{move || store.preview_error.get()}</p>
            <CosButton size=CosButtonSize::Sm hidden=move || store.preview_error.get().is_none()
                on_click=Callback::new(move |_| store.preview_refresh.update(|n| *n += 1))>
                {move || i18n.t("common.retry")}
            </CosButton>
            <pre class="source-preview-text">{move || store.preview.get()}</pre>
        </AppDialog>
        <AppDialog
            open=Signal::derive(move || store.rename_for.get().is_some())
            title_key="workbench.renameSource"
            test_id="rename-source-dialog"
            on_close=Callback::new(move |_| store.rename_for.set(None))
        >
            <form class="rail-note-form" on:submit=on_rename_doc>
                <input
                    type="text"
                    required
                    placeholder=move || i18n.t("workbench.sourceNamePlaceholder")
                    data-testid="rename-source-input"
                    prop:value=move || store.rename_value.get()
                    on:input=move |ev| store.rename_value.set(event_target_value(&ev))
                />
                <div class="rail-note-form-actions">
                    <CosButton on_click=Callback::new(move |_| store.rename_for.set(None))>
                        {move || i18n.t("commonCancel")}
                    </CosButton>
                    <CosButton kind=CosButtonKind::Primary button_type="submit" test_id="rename-source-submit" disabled=move || store.busy.get()>
                        {move || i18n.t("commonSave")}
                    </CosButton>
                </div>
            </form>
        </AppDialog>
        <AppDialog
            open=Signal::derive(move || store.is_creating_note.get() || store.editing_note_id.get().is_some())
            title_key="workbench.noteDialogTitle"
            test_id="note-dialog"
            wide=true
            on_close=Callback::new(move |_| {
                store.is_creating_note.set(false);
                store.editing_note_id.set(None);
            })
        >
            <form on:submit=on_save_note class="rail-note-form">
                <input
                    type="text"
                    placeholder=move || i18n.t("workbench.noteTitlePlaceholder")
                    data-testid="note-title-input"
                    prop:value=move || store.new_note_title.get()
                    on:input=move |ev| store.new_note_title.set(event_target_value(&ev))
                    required
                />
                <NoteEditor value=store.new_note_content/>
                <div class="rail-note-form-actions">
                    <CosButton on_click=Callback::new(move |_| {
                        store.is_creating_note.set(false);
                        store.editing_note_id.set(None);
                    })>
                        {move || i18n.t("commonCancel")}
                    </CosButton>
                    <CosButton kind=CosButtonKind::Primary button_type="submit" test_id="submit-note-btn" disabled=move || store.busy.get()>
                        {move || i18n.t("workbench.saveNote")}
                    </CosButton>
                </div>
            </form>
        </AppDialog>
        <AppDialog
            open=Signal::derive(move || store.show_upload.get())
            title_key="workbench.uploadTitle"
            test_id="upload-dialog"
            on_close=Callback::new(move |_| store.show_upload.set(false))
        >
            <p role="alert" hidden=move || store.action_error.get().is_none()>{move || store.action_error.get()}</p>
            <input type="file" hidden data-testid="workspace-file-input" accept=SESSION_FILE_ACCEPT node_ref=file_input
                on:change=move |_| {
                    #[cfg(target_arch = "wasm32")]
                    if let Some(file) = file_input.get().and_then(|i| i.files()).and_then(|f| f.item(0)) {
                        if let Some(input) = file_input.get_untracked() { input.set_value(""); }
                        upload_workspace_file(token, workspace_id, file, toaster, store);
                    }
                }/>
            <div
                class="source-add-dropzone"
                data-testid="source-dropzone"
                on:dragover=move |ev: leptos::ev::DragEvent| ev.prevent_default()
                on:drop=move |ev: leptos::ev::DragEvent| {
                    ev.prevent_default();
                    #[cfg(target_arch = "wasm32")]
                    if let Some(file) = ev.data_transfer().and_then(|d| d.files()).and_then(|f| f.get(0)) {
                        upload_workspace_file(token, workspace_id, file, toaster, store);
                    }
                }
            >
                <IconView kind=Icon::Upload size=24 class="source-add-icon"/>
                <p class="source-add-hint">{move || i18n.t("workbench.dropHint")}</p>
                <p class="source-add-types">{move || i18n.t("workbench.dropTypes")}</p>
            </div>
            <div class="source-add-chips">
                <CosButton icon=Icon::Upload test_id="upload-chip-file" disabled=move || store.busy.get()
                    on_click=Callback::new(move |_| { if let Some(input) = file_input.get() { input.click(); } })>
                    {move || i18n.t("workbench.uploadFile")}
                </CosButton>
                <CosButton icon=Icon::Link test_id="upload-chip-url" active=move || store.url_input_open.get() disabled=move || store.busy.get()
                    on_click=Callback::new(move |_| store.url_input_open.update(|v| *v = !*v))>
                    {move || i18n.t("workbench.uploadUrl")}
                </CosButton>
            </div>
            <Show when=move || store.url_input_open.get()>
                <form class="source-add-url" on:submit=move |ev| {
                    ev.prevent_default();
                    let tok = current_token(token);
                    let wid = workspace_id.get_untracked();
                    let url = store.source_url.get();
                    if url.trim().is_empty() { return; }
                    run_project_action(workspace_id, store, async move {
                        BrowserRestClient::new(&poc_api_base(), Some(tok))
                            .add_workspace_source_url(&wid, &url).await.map(|_| ())
                    }, Callback::new(move |_| {
                        toaster.push(t_now("workbench.linkSubmitted"));
                        store.source_url.set(String::new());
                        store.show_upload.set(false);
                    }));
                }>
                    <input type="url" required data-testid="workspace-url-input" prop:value=move || store.source_url.get()
                        placeholder=move || i18n.t("workbench.urlPlaceholder")
                        on:input=move |ev| store.source_url.set(event_target_value(&ev))/>
                    <CosButton size=CosButtonSize::Sm kind=CosButtonKind::Primary button_type="submit" test_id="workspace-url-submit" loading=move || store.busy.get()>
                        {move || i18n.t("workbench.addLink")}
                    </CosButton>
                </form>
            </Show>
        </AppDialog>
        <AppDialog
            open=Signal::derive(move || pending_nav.get().is_some())
            title_key="workbench.unsavedNoteTitle"
            test_id="unsaved-note-dialog"
            on_close=Callback::new(move |_| pending_nav.set(None))
        >
            <p class="chat-error">{move || i18n.t("workbench.unsavedNote")}</p>
            <div class="cos-btn-row">
                <CosButton test_id="unsaved-note-stay" on_click=Callback::new(move |_| pending_nav.set(None))>
                    {move || i18n.t("commonCancel")}
                </CosButton>
                <CosButton kind=CosButtonKind::Primary test_id="unsaved-note-leave" on_click={
                    let navigate = use_navigate();
                    Callback::new(move |_| {
                        if let Some(href) = pending_nav.get_untracked() {
                            pending_nav.set(None);
                            navigate(&href, NavigateOptions::default());
                        }
                    })
                }>
                    {move || i18n.t("workbench.unsavedNoteLeave")}
                </CosButton>
            </div>
        </AppDialog>
    }
}
