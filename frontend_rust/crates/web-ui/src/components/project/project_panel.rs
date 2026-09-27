use crate::api_base::poc_api_base;
use crate::components::notes::NoteEditor;
use crate::components::ui::{AppDialog, SidePanel, Toaster};
use crate::i18n::{t_now, use_i18n};
use contracts::documents::Document;
use contracts::workspaces::{Workspace, WorkspaceNote};
use leptos::prelude::*;
use leptos_router::hooks::query_signal;
use std::collections::HashSet;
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
    pub show_upload: RwSignal<bool>,
    pub upload_tab: RwSignal<String>,
    pub source_url: RwSignal<String>,
    pub paste_title: RwSignal<String>,
    pub paste_body: RwSignal<String>,
    pub preview: RwSignal<Option<String>>,
    pub preview_error: RwSignal<Option<String>>,
    pub preview_loading: RwSignal<bool>,
    pub preview_refresh: RwSignal<u64>,
    pub knowledge_scope: Signal<Vec<String>>,
    pub selected_scope: Signal<Vec<String>>,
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
            show_upload: RwSignal::new(false),
            upload_tab: RwSignal::new("file".to_string()),
            source_url: RwSignal::new(String::new()),
            paste_title: RwSignal::new(String::new()),
            paste_body: RwSignal::new(String::new()),
            preview: RwSignal::new(None),
            preview_error: RwSignal::new(None),
            preview_loading: RwSignal::new(false),
            preview_refresh: RwSignal::new(0),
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
            Err(err) => store.action_error.set(Some(err.to_string())),
        }
    });
}

pub(crate) fn start_file_upload(
    token: RwSignal<String>,
    workspace_id: Signal<String>,
    file_input: NodeRef<leptos::html::Input>,
    toaster: Toaster,
    store: ProjectStore,
) {
    #[cfg(target_arch = "wasm32")]
    {
        let Some(file) = file_input
            .get()
            .and_then(|i| i.files())
            .and_then(|f| f.item(0))
        else {
            store.action_error.set(Some(t_now("workbench.chooseFile")));
            return;
        };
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
                if let Some(input) = file_input.get_untracked() {
                    input.set_value("");
                }
            }),
        );
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (token, workspace_id, file_input, toaster, store);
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
                }
                Err(err) => store.load_error.set(Some(err.to_string())),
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
    crate::components::notes::draft::guard(
        workspace_id,
        Signal::derive(move || {
            !store.new_note_title.get().is_empty() || !store.new_note_content.get().is_empty()
        }),
    );

    // 处理中资料轮询（5s，空闲时）。
    Effect::new(move |_| {
        let processing = store
            .documents
            .with(|docs| docs.iter().any(|doc| !matches!(doc.status.as_str(), "completed" | "failed" | "upload_invalid")));
        #[cfg(target_arch = "wasm32")]
        if processing {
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
        let _ = processing;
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
        if !docs.iter().any(|doc| doc.id == id) {
            store
                .preview_error
                .set(Some(i18n.t("workbench.sourceUnavailable")));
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
                Ok(data) => store.preview.set(Some(data.content)),
                Err(err) => store.preview_error.set(Some(err.to_string())),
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

    let on_create_note = move |ev: leptos::ev::SubmitEvent| {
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
        run_project_action(
            workspace_id,
            store,
            async move {
                BrowserRestClient::new(&poc_api_base(), Some(tok))
                    .create_workspace_note(&wid, &title, &content)
                    .await
                    .map(|_| ())
            },
            Callback::new(move |_| {
                store.new_note_title.set(String::new());
                store.new_note_content.set(String::new());
                store.is_creating_note.set(false);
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
        <p role="alert" data-testid="project-action-error">{move || store.action_error.get()}</p>
        <SidePanel
            open=store.panel_open
            title=Signal::derive(move || {
                i18n.t(if store.active_tab.get() == "notes" { "workbench.notesTab" } else { "workbench.sourcesTab" })
            })
        >
            <div class="rail-tabs">
                <button
                    type="button"
                    class=move || if store.active_tab.get() == "sources" { "rail-tab is-active" } else { "rail-tab" }
                    data-testid="tab-sources"
                    on:click=move |_| store.active_tab.set("sources")
                >
                    {move || i18n.t("workbench.sourcesTab")}
                </button>
                <button
                    type="button"
                    class=move || if store.active_tab.get() == "notes" { "rail-tab is-active" } else { "rail-tab" }
                    data-testid="tab-notes"
                    on:click=move |_| store.active_tab.set("notes")
                >
                    {move || i18n.t("workbench.notesTab")}
                </button>
            </div>
            <div class="rail-content">
                <Show when=move || store.active_tab.get() == "sources">
                    <section class="rail-section" data-testid="sources-section">
                        <div class="rail-section-header">
                            <span class="rail-section-title">{move || i18n.t("workbench.fileList")}</span>
                            <span class="rail-section-count">
                                {move || {
                                    let count = store.documents.get().len().to_string();
                                    i18n.tf("workbench.docCount", &[("count", count.as_str())])
                                }}
                            </span>
                            <button
                                type="button"
                                class="cos-btn cos-btn--sm"
                                data-testid="open-upload"
                                on:click=move |_| store.show_upload.set(true)
                            >
                                {move || i18n.t("workbench.upload")}
                            </button>
                        </div>
                        <p class="page-status-empty" data-testid="sources-empty"
                            hidden=move || store.loading.get() || store.load_error.get().is_some() || !store.documents.get().is_empty()>
                            {move || i18n.t("workbench.sourcesEmpty")}
                        </p>
                        <div class="chat-session-error" hidden=move || store.load_error.get().is_none() data-testid="workbench-load-error">
                            <p role="alert" class="chat-error">{move || store.load_error.get()}</p>
                            <button type="button" class="cos-btn cos-btn--sm"
                                on:click=move |_| store.refresh_gen.update(|n| *n += 1)>
                                {move || i18n.t("common.retry")}
                            </button>
                        </div>
                        <ul class="rail-doc-list">
                            <For
                                each=move || store.documents.get()
                                key=|doc| (doc.id.clone(), doc.status.clone(), doc.file_name.clone())
                                children=move |doc| {
                                    let doc_id = doc.id.clone();
                                    let select_id = doc.id.clone();
                                    let checked_id = doc.id.clone();
                                    let preview_id = doc.id.clone();
                                    let status_key = match doc.status.as_str() {
                                        "completed" => "dashboardStatusReady",
                                        "failed" | "upload_invalid" => "dashboardStatusFailed",
                                        _ => "dashboardStatusProcessing",
                                    };
                                    view! {
                                        <li class="rail-doc-item" data-testid="workspace-doc-item" data-status=doc.status.clone()>
                                            <label class="rail-doc-select">
                                                <input
                                                    type="checkbox"
                                                    data-testid="doc-select"
                                                    disabled=doc.status != "completed"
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
                                            <div class="rail-doc-info">
                                                <button type="button" class="rail-doc-name" data-testid="preview-doc"
                                                    on:click=move |_| set_source_query.set(Some(preview_id.clone()))>
                                                    {doc.file_name}
                                                </button>
                                                <span class="rail-doc-status">{move || i18n.t(status_key)}</span>
                                            </div>
                                            <span class="cos-row-actions">
                                                <button
                                                    type="button"
                                                    class="cos-btn cos-btn--sm cos-btn--danger"
                                                    data-testid="delete-doc-btn" disabled=move || store.busy.get()
                                                    on:click=move |_| on_delete_doc(doc_id.clone())
                                                >
                                                    {move || i18n.t("dashboardActionDelete")}
                                                </button>
                                            </span>
                                        </li>
                                    }
                                }
                            />
                        </ul>
                    </section>
                </Show>
                <Show when=move || store.active_tab.get() == "notes">
                    <section class="rail-section" data-testid="notes-section">
                        <div class="rail-section-header">
                            <span class="rail-section-title">{move || i18n.t("workbench.notesTab")}</span>
                            <button
                                type="button"
                                class="cos-btn cos-btn--sm"
                                data-testid="btn-new-note"
                                on:click=move |_| store.is_creating_note.set(true)
                            >
                                {move || i18n.t("workbench.newNote")}
                            </button>
                        </div>
                        <Show when=move || store.is_creating_note.get()>
                            <form on:submit=on_create_note class="rail-note-form">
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
                                    <button type="button" class="cos-btn"
                                        on:click=move |_| store.is_creating_note.set(false)>
                                        {move || i18n.t("commonCancel")}
                                    </button>
                                    <button type="submit" class="cos-btn cos-btn--primary"
                                        data-testid="submit-note-btn" disabled=move || store.busy.get()>
                                        {move || i18n.t("workbench.saveNote")}
                                    </button>
                                </div>
                            </form>
                        </Show>
                        <ul class="rail-note-list">
                            <For
                                each=move || store.notes.get()
                                key=|note| (note.id.clone(), note.title.clone(), note.preview.clone())
                                children=move |note| {
                                    let note_id = note.id.clone();
                                    view! {
                                        <li class="rail-note-item" data-testid="workspace-note-item">
                                            <div class="rail-note-info">
                                                <span class="rail-note-title">{note.title}</span>
                                                <p class="rail-note-preview">{note.preview}</p>
                                            </div>
                                            <span class="cos-row-actions">
                                                <button
                                                    type="button"
                                                    class="cos-btn cos-btn--sm cos-btn--danger"
                                                    data-testid="delete-note-btn" disabled=move || store.busy.get()
                                                    on:click=move |_| on_delete_note(note_id.clone())
                                                >
                                                    {move || i18n.t("dashboardActionDelete")}
                                                </button>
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
            <button type="button" hidden=move || store.preview_error.get().is_none()
                on:click=move |_| store.preview_refresh.update(|n| *n += 1)>
                {move || i18n.t("common.retry")}
            </button>
            <pre class="source-preview-text">{move || store.preview.get()}</pre>
        </AppDialog>
        <AppDialog
            open=Signal::derive(move || store.show_upload.get())
            title_key="workbench.uploadTitle"
            test_id="upload-dialog"
            on_close=Callback::new(move |_| store.show_upload.set(false))
        >
            <p role="alert">{move || store.action_error.get()}</p>
            <div class="upload-tabs">
                <button type="button" data-testid="upload-tab-file" on:click=move |_| store.upload_tab.set("file".into())>{move || i18n.t("workbench.uploadFile")}</button>
                <button type="button" data-testid="upload-tab-url" on:click=move |_| store.upload_tab.set("url".into())>{move || i18n.t("workbench.uploadUrl")}</button>
                <button type="button" data-testid="upload-tab-paste" on:click=move |_| store.upload_tab.set("paste".into())>{move || i18n.t("workbench.uploadPaste")}</button>
            </div>
            <div hidden=move || store.upload_tab.get() != "file">
                <input type="file" data-testid="workspace-file-input" accept=SESSION_FILE_ACCEPT node_ref=file_input/>
                <button type="button" data-testid="workspace-file-submit" disabled=move || store.busy.get()
                    on:click=move |_| start_file_upload(token, workspace_id, file_input, toaster, store)>
                    {move || i18n.t("workbench.startUpload")}
                </button>
            </div>
            <div hidden=move || store.upload_tab.get() != "url">
                <input type="url" data-testid="workspace-url-input" prop:value=move || store.source_url.get()
                    on:input=move |ev| store.source_url.set(event_target_value(&ev))/>
                <button type="button" data-testid="workspace-url-submit" disabled=move || store.busy.get()
                    on:click=move |_| {
                        let tok = current_token(token);
                        let wid = workspace_id.get_untracked();
                        let url = store.source_url.get();
                        run_project_action(workspace_id, store, async move {
                            BrowserRestClient::new(&poc_api_base(), Some(tok))
                                .add_workspace_source_url(&wid, &url).await.map(|_| ())
                        }, Callback::new(move |_| {
                            toaster.push(t_now("workbench.linkSubmitted"));
                            store.source_url.set(String::new());
                            store.show_upload.set(false);
                        }));
                    }>
                    {move || i18n.t("workbench.addLink")}
                </button>
            </div>
            <div hidden=move || store.upload_tab.get() != "paste">
                <input data-testid="workspace-paste-title" prop:value=move || store.paste_title.get()
                    on:input=move |ev| store.paste_title.set(event_target_value(&ev))/>
                <textarea data-testid="workspace-paste-body" prop:value=move || store.paste_body.get()
                    on:input=move |ev| store.paste_body.set(event_target_value(&ev))></textarea>
                <button type="button" data-testid="workspace-paste-submit" disabled=move || store.busy.get()
                    on:click=move |_| {
                        let tok = current_token(token);
                        let wid = workspace_id.get_untracked();
                        let title = store.paste_title.get();
                        let content = store.paste_body.get();
                        run_project_action(workspace_id, store, async move {
                            BrowserRestClient::new(&poc_api_base(), Some(tok))
                                .add_workspace_source_paste(&wid, &title, &content).await.map(|_| ())
                        }, Callback::new(move |_| {
                            toaster.push(t_now("workbench.textSubmitted"));
                            store.paste_title.set(String::new());
                            store.paste_body.set(String::new());
                            store.show_upload.set(false);
                        }));
                    }>
                    {move || i18n.t("workbench.addText")}
                </button>
            </div>
        </AppDialog>
    }
}
