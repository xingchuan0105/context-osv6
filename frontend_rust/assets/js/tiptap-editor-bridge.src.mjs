import { Editor } from "@tiptap/core";
import StarterKit from "@tiptap/starter-kit";
import { Markdown } from "@tiptap/markdown";
import { Placeholder, UndoRedo } from "@tiptap/extensions";

// 与生产前端 workspace-note-editor-tiptap.tsx 对齐：
// Leptos 侧渲染工具栏，桥接层提供命令执行与状态订阅。
function escapeHtml(value) {
  return value
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

function isLikelyUrl(value) {
  return /^(https?:\/\/|mailto:|tel:|www\.)\S+$/i.test(value.trim());
}

function normalizeLinkHref(value) {
  if (!value.trim()) return "";
  if (/^[a-z]+:\/\//i.test(value) || value.startsWith("mailto:") || value.startsWith("tel:")) {
    return value.trim();
  }
  return `https://${value.trim()}`;
}

function sanitizePastedHref(value) {
  const href = value.trim();
  if (!href) return "";
  if (/^(https?:\/\/|mailto:|tel:)/i.test(href) || href.startsWith("/") || href.startsWith("#")) {
    return href;
  }
  return "";
}

function sanitizePastedNode(node) {
  if (node.nodeType === Node.TEXT_NODE) {
    return escapeHtml(node.textContent ?? "");
  }
  if (!(node instanceof HTMLElement)) return "";

  const tag = node.tagName.toLowerCase();
  const content = Array.from(node.childNodes).map(sanitizePastedNode).join("");
  if (tag === "br") return "<br>";
  if (tag === "strong" || tag === "b") return content ? `<strong>${content}</strong>` : "";
  if (tag === "em" || tag === "i") return content ? `<em>${content}</em>` : "";
  if (tag === "a") {
    const href = sanitizePastedHref(node.getAttribute("href") ?? "");
    return href ? `<a href="${escapeHtml(href)}">${content || escapeHtml(href)}</a>` : content;
  }
  if (tag === "p" || tag === "h1" || tag === "h2") return content.trim() ? `<${tag}>${content}</${tag}>` : "";
  if (tag === "ul" || tag === "ol") return content.trim() ? `<${tag}>${content}</${tag}>` : "";
  if (tag === "li") return content.trim() ? `<li>${content}</li>` : "";
  return content;
}

function plainTextToHtml(value) {
  const normalized = value.replace(/\r\n?/g, "\n").trim();
  if (!normalized) return "";
  return normalized
    .split(/\n{2,}/)
    .map((paragraph) => `<p>${paragraph.split("\n").map((line) => escapeHtml(line)).join("<br>")}</p>`)
    .join("");
}

function sanitizePastedHtml(value) {
  const doc = new DOMParser().parseFromString(value, "text/html");
  const sanitized = Array.from(doc.body.childNodes).map(sanitizePastedNode).join("");
  return sanitized.trim() ? sanitized : plainTextToHtml(doc.body.textContent ?? "");
}

export function initNoteEditor(mountEl, initialMarkdown, onUpdate, onStateChange, placeholder) {
  const editor = new Editor({
    element: mountEl,
    extensions: [
      StarterKit.configure({
        blockquote: false,
        code: false,
        codeBlock: false,
        heading: { levels: [1, 2] },
        horizontalRule: false,
        link: { openOnClick: false },
        strike: false,
        underline: false,
        undoRedo: false,
      }),
      Markdown,
      Placeholder.configure({ placeholder: placeholder || "开始记录..." }),
      UndoRedo.configure({ depth: 100, newGroupDelay: 500 }),
    ],
    content: initialMarkdown || "",
    editorProps: {
      attributes: {
        class: "note-editor-prose",
        spellcheck: "true",
      },
      handleKeyDown(_view, event) {
        if (event.key === "Enter" && event.shiftKey && !event.altKey && !event.ctrlKey && !event.metaKey) {
          return editor.chain().focus().insertContent("<br>", { contentType: "html" }).run();
        }
        if (
          event.key === "Enter" &&
          !event.shiftKey && !event.altKey && !event.ctrlKey && !event.metaKey &&
          editor.isActive("heading")
        ) {
          const { empty, $from } = editor.state.selection;
          if (empty && $from.parentOffset === $from.parent.content.size) {
            return editor.chain().focus().splitBlock().setParagraph().run();
          }
        }
        return false;
      },
      handlePaste(_view, event) {
        if (!event.clipboardData) return false;
        const text = event.clipboardData.getData("text/plain");
        const html = event.clipboardData.getData("text/html");

        if (text.trim() && !editor.state.selection.empty && isLikelyUrl(text)) {
          event.preventDefault();
          editor.chain().focus().extendMarkRange("link").setLink({ href: normalizeLinkHref(text) }).run();
          return true;
        }
        if (html.trim()) {
          const sanitized = sanitizePastedHtml(html);
          if (sanitized) {
            event.preventDefault();
            editor.commands.insertContent(sanitized, { contentType: "html" });
            return true;
          }
        }
        if (text) {
          const htmlText = plainTextToHtml(text);
          if (htmlText) {
            event.preventDefault();
            editor.commands.insertContent(htmlText, { contentType: "html" });
            return true;
          }
        }
        return false;
      },
    },
    onUpdate({ editor: current }) {
      const markdown = current.storage.markdown?.getMarkdown?.() ?? current.getText();
      onUpdate(markdown);
      emitState();
    },
    onSelectionUpdate: emitState,
    onTransaction: emitState,
  });

  function emitState() {
    onStateChange?.(getState());
  }

  function getState() {
    const blockStyle = editor.isActive("heading", { level: 1 })
      ? "h1"
      : editor.isActive("heading", { level: 2 })
        ? "h2"
        : "p";
    return {
      blockStyle,
      bold: editor.isActive("bold"),
      italic: editor.isActive("italic"),
      link: editor.isActive("link"),
      linkHref: editor.getAttributes("link").href ?? "",
      orderedList: editor.isActive("orderedList"),
      unorderedList: editor.isActive("bulletList"),
      selectionEmpty: editor.state.selection.empty,
      canUndo: editor.can().chain().focus().undo().run(),
      canRedo: editor.can().chain().focus().redo().run(),
    };
  }

  function exec(action, arg) {
    const chain = editor.chain().focus();
    switch (action) {
      case "undo": editor.chain().focus().undo().run(); break;
      case "redo": editor.chain().focus().redo().run(); break;
      case "bold": chain.toggleBold().run(); break;
      case "italic": chain.toggleItalic().run(); break;
      case "set-paragraph": chain.setParagraph().run(); break;
      case "set-heading": chain.setHeading({ level: arg === "h1" ? 1 : 2 }).run(); break;
      case "ordered-list": chain.toggleOrderedList().run(); break;
      case "unordered-list": chain.toggleBulletList().run(); break;
      case "clear-format": chain.unsetAllMarks().clearNodes().run(); break;
      case "set-link": {
        const href = normalizeLinkHref(String(arg ?? ""));
        if (!href) { chain.extendMarkRange("link").unsetLink().run(); break; }
        chain.extendMarkRange("link").setLink({ href }).run();
        break;
      }
      case "unset-link": chain.extendMarkRange("link").unsetLink().run(); break;
    }
    emitState();
  }

  emitState();
  return {
    destroy() { editor.destroy(); },
    exec,
    getMarkdown() { return editor.storage.markdown?.getMarkdown?.() ?? editor.getText(); },
    getState,
    setMarkdown(markdown) { editor.commands.setContent(markdown || ""); emitState(); },
    focus() { editor.commands.focus(); },
  };
}
