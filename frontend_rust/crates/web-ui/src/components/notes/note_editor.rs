use crate::i18n::use_i18n;
use leptos::prelude::*;

// 与生产前端 workspace-note-editor-tiptap.tsx 对齐：Leptos 渲染工具栏与链接面板，
// JS 桥接层（tiptap-editor-bridge.mjs）提供 exec/getState/onStateChange。
#[derive(Clone, Default)]
struct ToolbarState {
    block_style: String,
    bold: bool,
    italic: bool,
    link: bool,
    link_href: String,
    ordered_list: bool,
    unordered_list: bool,
    selection_empty: bool,
    can_undo: bool,
    can_redo: bool,
}

#[cfg(target_arch = "wasm32")]
fn read_toolbar_state(value: wasm_bindgen::JsValue) -> ToolbarState {
    let get = |key: &str| js_sys::Reflect::get(&value, &wasm_bindgen::JsValue::from_str(key)).ok();
    let flag = |key: &str| get(key).and_then(|v| v.as_bool()).unwrap_or(false);
    let text = |key: &str| get(key).and_then(|v| v.as_string()).unwrap_or_default();
    ToolbarState {
        block_style: text("blockStyle"),
        bold: flag("bold"),
        italic: flag("italic"),
        link: flag("link"),
        link_href: text("linkHref"),
        ordered_list: flag("orderedList"),
        unordered_list: flag("unorderedList"),
        selection_empty: flag("selectionEmpty"),
        can_undo: flag("canUndo"),
        can_redo: flag("canRedo"),
    }
}

fn tool_button(
    test_id: &'static str,
    label_key: &'static str,
    icon: impl IntoView + 'static,
    active: impl Fn() -> bool + 'static + Send + Sync,
    disabled: impl Fn() -> bool + 'static + Send + Sync,
    on_click: impl Fn() + 'static + Send + Sync,
) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <button
            type="button"
            class=move || if active() { "note-tool note-tool-active" } else { "note-tool" }
            data-testid=test_id
            aria-label=move || i18n.t(label_key)
            title=move || i18n.t(label_key)
            disabled=move || disabled()
            on:mousedown=move |ev| ev.prevent_default()
            on:click=move |_| on_click()
        >
            {icon}
        </button>
    }
}

#[component]
pub fn NoteEditor(value: RwSignal<String>) -> impl IntoView {
    let i18n = use_i18n();
    let host = NodeRef::<leptos::html::Div>::new();
    let ready = RwSignal::new(false);
    let toolbar = RwSignal::new(ToolbarState::default());
    let link_panel_open = RwSignal::new(false);
    let link_draft = RwSignal::new(String::new());
    // 桥接实例：exec 命令与生命周期销毁都经它。
    #[cfg(target_arch = "wasm32")]
    let editor_handle = StoredValue::new_local(None::<js_sys::Object>);

    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        use wasm_bindgen::JsValue;
        use wasm_bindgen_futures::JsFuture;
        let value = value;
        let lifecycle = StoredValue::new_local(
            None::<(js_sys::Object, wasm_bindgen::closure::Closure<dyn FnMut(JsValue)>, wasm_bindgen::closure::Closure<dyn FnMut(JsValue)>)>,
        );
        on_cleanup(move || {
            lifecycle.try_update_value(|handle| {
                if let Some((editor, _cb_update, _cb_state)) = handle.take() {
                    if let Ok(destroy) = js_sys::Reflect::get(&editor, &JsValue::from_str("destroy"))
                        .and_then(|v| v.dyn_into::<js_sys::Function>())
                    {
                        let _ = destroy.call0(&editor);
                    }
                }
            });
        });
        Effect::new(move |_| {
            let Some(el) = host.get() else { return; };
            if editor_handle.get_value().is_some() { return; }
            let value = value;
            let lifecycle = lifecycle;
            let editor_handle = editor_handle;
            let toolbar = toolbar;
            leptos::task::spawn_local(async move {
                let Ok(promise) = js_sys::eval("import('/js/tiptap-editor-bridge.mjs')")
                    .and_then(|v| v.dyn_into::<js_sys::Promise>())
                else { return; };
                let Ok(module) = JsFuture::from(promise).await else { return; };
                if lifecycle.is_disposed() { return; }
                let Ok(init) = js_sys::Reflect::get(&module, &JsValue::from_str("initNoteEditor")) else { return; };

                let cb_update = wasm_bindgen::closure::Closure::wrap(Box::new(move |md: JsValue| {
                    if let Some(text) = md.as_string() {
                        value.set(text);
                    }
                }) as Box<dyn FnMut(JsValue)>);
                let cb_state = wasm_bindgen::closure::Closure::wrap(Box::new(move |state: JsValue| {
                    toolbar.set(read_toolbar_state(state));
                }) as Box<dyn FnMut(JsValue)>);

                let args = js_sys::Array::new();
                args.push(&el);
                args.push(&JsValue::from_str(&value.get_untracked()));
                args.push(cb_update.as_ref());
                args.push(cb_state.as_ref());
                args.push(&JsValue::from_str(&crate::i18n::t_now("note.contentPlaceholder")));
                let func: js_sys::Function = init.unchecked_into();
                if let Ok(editor) = func.apply(&JsValue::NULL, &args).and_then(|v| v.dyn_into::<js_sys::Object>()) {
                    editor_handle.set_value(Some(editor.clone()));
                    lifecycle.set_value(Some((editor, cb_update, cb_state)));
                    ready.set(true);
                }
            });
        });
        // 外部改写 value（如打开既有笔记）→ 同步回编辑器。
        let editor_handle = editor_handle;
        Effect::new(move |_| {
            let v = value.get();
            let Some(editor) = editor_handle.get_value() else { return; };
            let current = js_sys::Reflect::get(&editor, &JsValue::from_str("getMarkdown"))
                .and_then(|f| f.dyn_into::<js_sys::Function>())
                .and_then(|f| f.call0(&editor))
                .ok()
                .and_then(|v| v.as_string())
                .unwrap_or_default();
            if current != v {
                if let Ok(setter) = js_sys::Reflect::get(&editor, &JsValue::from_str("setMarkdown"))
                    .and_then(|f| f.dyn_into::<js_sys::Function>())
                {
                    let _ = setter.call1(&editor, &JsValue::from_str(&v));
                }
            }
        });
    }

    #[cfg(target_arch = "wasm32")]
    let exec = move |action: &str, arg: Option<String>| {
        use wasm_bindgen::JsCast;
        use wasm_bindgen::JsValue;
        let Some(editor) = editor_handle.get_value() else { return; };
        if let Ok(func) = js_sys::Reflect::get(&editor, &JsValue::from_str("exec"))
            .and_then(|f| f.dyn_into::<js_sys::Function>())
        {
            let arg = arg.map(|text| JsValue::from_str(&text)).unwrap_or(JsValue::UNDEFINED);
            let _ = func.call2(&editor, &JsValue::from_str(action), &arg);
        }
    };
    #[cfg(not(target_arch = "wasm32"))]
    let exec = |_: &str, _: Option<String>| {};

    view! {
        <div class="note-editor" data-testid="note-editor" data-ready=move || ready.get().to_string()>
            <div class="note-toolbar" role="toolbar" aria-label=move || i18n.t("note.toolbar") hidden=move || !ready.get()>
                {tool_button("note-tool-undo", "note.undo",
                    view! { <svg aria-hidden="true" class="note-tool-icon" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path d="M9 8 5 12l4 4" stroke-linecap="round" stroke-linejoin="round" stroke-width="1.9"/><path d="M6 12h6.25c3.73 0 6.75 3.02 6.75 6.75" stroke-linecap="round" stroke-linejoin="round" stroke-width="1.9"/></svg> },
                    || false,
                    move || !toolbar.get().can_undo,
                    move || exec("undo", None))}
                {tool_button("note-tool-redo", "note.redo",
                    view! { <svg aria-hidden="true" class="note-tool-icon" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path d="m15 8 4 4-4 4" stroke-linecap="round" stroke-linejoin="round" stroke-width="1.9"/><path d="M18 12h-6.25C8.02 12 5 15.02 5 18.75" stroke-linecap="round" stroke-linejoin="round" stroke-width="1.9"/></svg> },
                    || false,
                    move || !toolbar.get().can_redo,
                    move || exec("redo", None))}
                <span class="note-tool-select">
                    <select
                        aria-label=move || i18n.t("note.blockStyle")
                        class="note-tool note-tool-select-control"
                        data-testid="note-tool-style"
                        prop:value=move || toolbar.get().block_style
                        on:change=move |ev| {
                        let block_kind = event_target_value(&ev);
                        exec(if block_kind == "p" { "set-paragraph" } else { "set-heading" }, Some(block_kind));
                    }
                    >
                        <option value="p">{move || i18n.t("note.styleBody")}</option>
                        <option value="h1">{move || i18n.t("note.styleH1")}</option>
                        <option value="h2">{move || i18n.t("note.styleH2")}</option>
                    </select>
                </span>
                {tool_button("note-tool-bold", "note.bold",
                    view! { <span class="note-tool-glyph-strong">"B"</span> },
                    move || toolbar.get().bold,
                    || false,
                    move || exec("bold", None))}
                {tool_button("note-tool-italic", "note.italic",
                    view! { <span class="note-tool-glyph-emphasis">"I"</span> },
                    move || toolbar.get().italic,
                    || false,
                    move || exec("italic", None))}
                {tool_button("note-tool-link", "note.link",
                    view! { <svg aria-hidden="true" class="note-tool-icon" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path d="M10.5 13.5 13.5 10.5" stroke-linecap="round" stroke-linejoin="round" stroke-width="1.9"/><path d="M8.25 15.75 6.5 17.5a3 3 0 1 1-4.24-4.24L4 11.5" stroke-linecap="round" stroke-linejoin="round" stroke-width="1.9"/><path d="m15.75 8.25 1.75-1.75a3 3 0 1 1 4.24 4.24L20 12.5" stroke-linecap="round" stroke-linejoin="round" stroke-width="1.9"/></svg> },
                    move || toolbar.get().link || link_panel_open.get(),
                    move || !toolbar.get().link && toolbar.get().selection_empty,
                    move || {
                        if link_panel_open.get() {
                            link_panel_open.set(false);
                            return;
                        }
                        link_draft.set(toolbar.get().link_href);
                        link_panel_open.set(true);
                    })}
                {tool_button("note-tool-ordered-list", "note.orderedList",
                    view! { <svg aria-hidden="true" class="note-tool-icon-wide" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path d="M10 7h10M10 12h10M10 17h10" stroke-linecap="round" stroke-width="1.9"/><path d="M4.5 6.25h.5v4M4 10.25h2" stroke-linecap="round" stroke-linejoin="round" stroke-width="1.7"/><path d="M4 15.25c.25-.67.78-1 1.6-1 .86 0 1.4.42 1.4 1.12 0 .57-.3.96-1.45 2.08L4 19.25h3" stroke-linecap="round" stroke-linejoin="round" stroke-width="1.7"/></svg> },
                    move || toolbar.get().ordered_list,
                    || false,
                    move || exec("ordered-list", None))}
                {tool_button("note-tool-unordered-list", "note.unorderedList",
                    view! { <svg aria-hidden="true" class="note-tool-icon-wide" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path d="M10 7h10M10 12h10M10 17h10" stroke-linecap="round" stroke-width="1.9"/><circle cx="5" cy="7" r="1.1" fill="currentColor" stroke="none"/><circle cx="5" cy="12" r="1.1" fill="currentColor" stroke="none"/><circle cx="5" cy="17" r="1.1" fill="currentColor" stroke="none"/></svg> },
                    move || toolbar.get().unordered_list,
                    || false,
                    move || exec("unordered-list", None))}
                {tool_button("note-tool-clear-format", "note.clearFormat",
                    view! { <svg aria-hidden="true" class="note-tool-icon" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path d="M5 5h9l5 5-9 9-5-5 4-4" stroke-linecap="round" stroke-linejoin="round" stroke-width="1.9"/><path d="M14 5 5 14" stroke-linecap="round" stroke-width="1.9"/><path d="M14.5 18.5h5" stroke-linecap="round" stroke-width="1.9"/></svg> },
                    || false,
                    || false,
                    move || exec("clear-format", None))}
            </div>
            <div class="note-link-panel" data-testid="note-link-panel" hidden=move || !link_panel_open.get()>
                <input
                    type="text"
                    class="note-link-input"
                    data-testid="note-link-input"
                    placeholder=move || i18n.t("note.linkPlaceholder")
                    prop:value=move || link_draft.get()
                    on:input=move |ev| link_draft.set(event_target_value(&ev))
                    on:keydown=move |ev| {
                        if ev.key() == "Enter" {
                            ev.prevent_default();
                            exec("set-link", Some(link_draft.get()));
                            link_panel_open.set(false);
                        } else if ev.key() == "Escape" {
                            ev.prevent_default();
                            ev.stop_propagation();
                            link_panel_open.set(false);
                        }
                    }
                />
                <button type="button" class="note-link-apply" data-testid="note-link-apply" disabled=move || link_draft.get().trim().is_empty() && !toolbar.get().link
                    on:click=move |_| {
                        exec("set-link", Some(link_draft.get()));
                        link_panel_open.set(false);
                    }>{move || i18n.t("note.apply")}</button>
                <button type="button" class="note-link-danger" data-testid="note-link-remove" hidden=move || !toolbar.get().link
                    on:click=move |_| {
                        exec("unset-link", None);
                        link_draft.set(String::new());
                        link_panel_open.set(false);
                    }>{move || i18n.t("note.remove")}</button>
                <button type="button" class="note-link-cancel" on:click=move |_| link_panel_open.set(false)>{move || i18n.t("commonCancel")}</button>
            </div>
            <div class="note-editor-host" node_ref=host data-testid="note-editor-host" hidden=move || !ready.get()></div>
            <textarea
                class="note-editor-fallback"
                data-testid="note-content-input"
                hidden=move || ready.get()
                rows=4
                prop:value=move || value.get()
                on:input=move |ev| value.set(event_target_value(&ev))
            ></textarea>
        </div>
    }
}

