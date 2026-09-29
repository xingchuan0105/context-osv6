use crate::components::icons::{Icon, IconView};
use crate::components::shell::AppShell;
use crate::i18n::{UiLocale, use_i18n};
use leptos::prelude::*;

/// D-REL release notes (Grok two-column: date rail | grouped entries).
/// Discipline: every product release appends one entry here — keep newest first.
pub struct ReleaseEntry {
    pub date: &'static str,
    pub group_zh: &'static str,
    pub group_en: &'static str,
    pub items_zh: &'static [&'static str],
    pub items_en: &'static [&'static str],
}

pub const RELEASE_NOTES: &[ReleaseEntry] = &[
    ReleaseEntry {
        date: "2026-09-28",
        group_zh: "分享与笔记",
        group_en: "Sharing & notes",
        items_zh: &[
            "分享中心升级为单页：开关、有效期、链接、成员邀请、访问趋势与活动记录",
            "笔记编辑器改为弹窗富文本（标题 / 加粗 / 斜体 / 列表 / 链接），支持继续编辑",
            "公开分享页与应用会话列表完全隔离",
        ],
        items_en: &[
            "Share center is now a single page: enable switch, validity, link actions, member invites, access trend and activity",
            "Note editor is now a rich-text dialog (headings, bold, italic, lists, links) with edit-in-place support",
            "Public share pages are fully isolated from private session history",
        ],
    },
    ReleaseEntry {
        date: "2026-09-28",
        group_zh: "账户与反馈",
        group_en: "Account & feedback",
        items_zh: &[
            "账户菜单新增帮助分组：帮助中心、发行说明与意见反馈",
            "意见反馈弹窗：分类（一般意见 / 报告问题）+ 描述，直达平台收件箱",
        ],
        items_en: &[
            "Account menu gains a Help group: help center, release notes and feedback",
            "New feedback dialog: category (general / bug report) plus description, delivered to the platform inbox",
        ],
    },
];

#[component]
pub fn ReleaseNotesPage() -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <AppShell title=Signal::derive(move || i18n.t("releaseNotes.title"))>
        <leptos_meta::Title text=move || i18n.t("pageTitle.releaseNotes")/>
        <div class="help-shell" data-testid="release-notes-page">
            <header class="help-header">
                <crate::components::shell::BackToContext/>
                <a href="/help" class="settings-back-link"><IconView kind=Icon::ArrowLeft size=14/>{move || i18n.t("releaseNotes.back")}</a>
                <h1 class="help-title">{move || i18n.t("releaseNotes.title")}</h1>
                <p class="help-subtitle">{move || i18n.t("releaseNotes.subtitle")}</p>
            </header>
            <main class="release-notes-list">
                {move || {
                    let is_en = i18n.locale.get() == UiLocale::En;
                    RELEASE_NOTES
                        .iter()
                        .map(|entry| {
                            let group = if is_en { entry.group_en } else { entry.group_zh };
                            let items: Vec<&'static str> = if is_en {
                                entry.items_en.to_vec()
                            } else {
                                entry.items_zh.to_vec()
                            };
                            view! {
                                <section class="release-entry" data-testid="release-entry">
                                    <div class="release-date">{entry.date}</div>
                                    <div class="release-body">
                                        <h2 class="release-group">{group}</h2>
                                        <ul class="release-items">
                                            {items
                                                .into_iter()
                                                .map(|item| view! { <li>{item}</li> })
                                                .collect::<Vec<_>>()}
                                        </ul>
                                    </div>
                                </section>
                            }
                        })
                        .collect::<Vec<_>>()
                }}
            </main>
        </div>
        </AppShell>
    }
}
