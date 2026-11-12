//! 帮助文档内容模型（ADR-0014）。
//! 事实是仓库内 Markdown：`content/help/{zh,en}/<section>/<slug>.md`，
//! 每文件头部 frontmatter 携带 title/description/updated（en 加 translated_from）。
//! 本模块是唯一注册表：路由解析、左导航、上一篇/下一篇、搜索、
//! `.md` twin 与 `llms.txt` 全部由 DOCS 清单驱动，禁止旁路维护。

pub mod markdown;

use crate::i18n::UiLocale;
use std::sync::OnceLock;

/// 帮助文分区；枚举顺序即左导航分组顺序。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum DocSection {
    Start,
    Chat,
    Project,
    Share,
    Api,
    Billing,
    Account,
    Troubleshoot,
    Reference,
}

impl DocSection {
    pub const ALL: &'static [DocSection] = &[
        DocSection::Start,
        DocSection::Chat,
        DocSection::Project,
        DocSection::Share,
        DocSection::Api,
        DocSection::Billing,
        DocSection::Account,
        DocSection::Troubleshoot,
        DocSection::Reference,
    ];

    pub fn i18n_key(self) -> &'static str {
        match self {
            DocSection::Start => "docsHelp.section.start",
            DocSection::Chat => "docsHelp.section.chat",
            DocSection::Project => "docsHelp.section.project",
            DocSection::Share => "docsHelp.section.share",
            DocSection::Api => "docsHelp.section.api",
            DocSection::Billing => "docsHelp.section.billing",
            DocSection::Account => "docsHelp.section.account",
            DocSection::Troubleshoot => "docsHelp.section.troubleshoot",
            DocSection::Reference => "docsHelp.section.reference",
        }
    }
}

/// Article：正文由 Markdown 渲染；其余 kind 走专用组件（同一文章壳）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DocKind {
    Article,
    ReleaseNotes,
    IntegrationsIndex,
    /// `/compare`、`/scenarios` 等下钻族的索引页：卡片按 `{path}/` 前缀自动派生。
    CollectionIndex,
}

#[derive(Debug, PartialEq)]
pub struct DocEntry {
    /// 跨语言配对的稳定 id（related、搜索、测试断言用）。
    pub id: &'static str,
    pub section: DocSection,
    /// canonical zh 路径；en 路径 = "/en" + path。
    /// 外部契约（/help/faq、/integrations/:client）直接落在该字段。
    pub path: &'static str,
    /// 分区内导航顺序；全局顺序 = 分区顺序 × nav_order。
    pub nav_order: u8,
    pub related: &'static [&'static str],
    pub kind: DocKind,
    /// kind::Page 条目的导航/面包屑标题 i18n 键（无 frontmatter 可取）。
    pub title_key: &'static str,
    pub zh: Option<&'static str>,
    pub en: Option<&'static str>,
}

/// 该条目是否存在 `/en/*` 可访问面：有英文译文，或本身是组件渲染的 Page 条目
/// （`zh`/`en` 都为空，但 `/en` 路由由同一组件渲染）。sitemap 与页面 hreflang
/// 必须用同一个判断，否则会出现「进了 sitemap 却没有双语回链」。
pub fn has_en_surface(entry: &DocEntry) -> bool {
    entry.en.is_some() || (entry.zh.is_none() && entry.en.is_none())
}

impl DocEntry {
    /// 当前 locale 下的展示标题：文章取 frontmatter（缺译回退另一语言），
    /// Page 条目取 i18n。无法解析时回退 slug，避免导航静默缺项。
    pub fn nav_title(&'static self, locale: UiLocale) -> String {
        if self.kind == DocKind::Article {
            if let Some(r) = resolve(self, locale) {
                return r.meta.title;
            }
        }
        if !self.title_key.is_empty() {
            return crate::i18n::lookup(locale, self.title_key);
        }
        self.path.rsplit('/').next().unwrap_or(self.id).to_string()
    }

    /// `<title>` 口径：导航标题要短（左导航、面包屑、卡片），搜索结果标题要带实体词。
    /// 两个口径分开维护，别让左导航去背 SEO 的债。只有聚合索引页需要长标题。
    pub fn seo_title(&'static self, locale: UiLocale) -> String {
        let key = match self.id {
            "compare-index" => "docsHelp.compareIndexSeo",
            "scenarios-index" => "docsHelp.scenariosIndexSeo",
            "integrations-index" => "docsHelp.integrationsIndexSeo",
            _ => return self.nav_title(locale),
        };
        crate::i18n::lookup(locale, key)
    }

    /// locale 下的落地路径：en 一律 `/en` 前缀（无译文走缺译提示的回退页）。
    pub fn locale_path(&self, locale: UiLocale) -> String {
        match locale {
            UiLocale::En => format!("/en{}", self.path),
            UiLocale::ZhCn => self.path.to_string(),
        }
    }
}

macro_rules! zh {
    ($path:literal) => {
        Some(include_str!(concat!("../../../../content/help/zh/", $path, ".md")))
    };
}
macro_rules! en {
    ($path:literal) => {
        Some(include_str!(concat!("../../../../content/help/en/", $path, ".md")))
    };
}

pub const DOCS: &[DocEntry] = &[
    // ---- 开始使用 ----
    DocEntry {
        id: "overview",
        section: DocSection::Start,
        path: "/help/getting-started/overview",
        nav_order: 1,
        related: &["quickstart", "chat-vs-project"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("getting-started/overview"),
        en: en!("getting-started/overview"),
    },
    DocEntry {
        id: "quickstart",
        section: DocSection::Start,
        path: "/help/getting-started/quickstart",
        nav_order: 2,
        related: &["chat-vs-project", "upload"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("getting-started/quickstart"),
        en: en!("getting-started/quickstart"),
    },
    DocEntry {
        id: "chat-vs-project",
        section: DocSection::Start,
        path: "/help/getting-started/chat-vs-project",
        nav_order: 3,
        related: &["overview", "attachments", "upload"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("getting-started/chat-vs-project"),
        en: en!("getting-started/chat-vs-project"),
    },
    // ---- 对话 ----
    DocEntry {
        id: "attachments",
        section: DocSection::Chat,
        path: "/help/chat/attachments",
        nav_order: 1,
        related: &["upload", "citations"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("chat/attachments"),
        en: en!("chat/attachments"),
    },
    DocEntry {
        id: "citations",
        section: DocSection::Chat,
        path: "/help/chat/citations",
        nav_order: 2,
        related: &["no-evidence", "attachments"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("chat/citations"),
        en: en!("chat/citations"),
    },
    DocEntry {
        id: "prompting",
        section: DocSection::Chat,
        path: "/help/chat/prompting",
        nav_order: 3,
        related: &["attachments", "organize", "no-evidence"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("chat/prompting"),
        en: en!("chat/prompting"),
    },
    // ---- 项目与资料 ----
    DocEntry {
        id: "upload",
        section: DocSection::Project,
        path: "/help/projects/upload",
        nav_order: 1,
        related: &["organize", "citations", "source-failed"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("projects/upload"),
        en: en!("projects/upload"),
    },
    DocEntry {
        id: "organize",
        section: DocSection::Project,
        path: "/help/projects/organize",
        nav_order: 2,
        related: &["upload", "no-evidence"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("projects/organize"),
        en: en!("projects/organize"),
    },
    // ---- 分享 ----
    DocEntry {
        id: "owner-pays",
        section: DocSection::Share,
        path: "/help/sharing/owner-pays",
        nav_order: 1,
        related: &["how-billing-works", "balance", "blocked"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("sharing/owner-pays"),
        en: en!("sharing/owner-pays"),
    },
    // ---- 接入与 API ----
    DocEntry {
        id: "api-access",
        section: DocSection::Api,
        path: "/help/api-access",
        nav_order: 1,
        related: &["agent-quickstart", "agents-api", "integrations-index", "faq"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("api-access"),
        en: en!("api-access"),
    },
    DocEntry {
        id: "agent-quickstart",
        section: DocSection::Api,
        path: "/help/api-access/agent-quickstart",
        nav_order: 2,
        related: &["api-access", "agents-api", "integrations-mcp"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("api-access/agent-quickstart"),
        en: en!("api-access/agent-quickstart"),
    },
    DocEntry {
        id: "agents-api",
        section: DocSection::Api,
        path: "/help/api-access/agents",
        nav_order: 3,
        related: &["agent-quickstart", "api-access"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("api-access/agents"),
        en: en!("api-access/agents"),
    },
    DocEntry {
        id: "integrations-index",
        section: DocSection::Api,
        path: "/integrations",
        nav_order: 4,
        related: &["api-access"],
        kind: DocKind::IntegrationsIndex,
        title_key: "docsHelp.integrationsIndex",
        zh: None,
        en: None,
    },
    DocEntry {
        id: "integrations-mcp",
        section: DocSection::Api,
        path: "/integrations/mcp",
        nav_order: 5,
        related: &["integrations-cursor", "integrations-claude", "agents-api"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("integrations/mcp"),
        en: en!("integrations/mcp"),
    },
    DocEntry {
        id: "integrations-cursor",
        section: DocSection::Api,
        path: "/integrations/cursor",
        nav_order: 6,
        related: &["integrations-mcp", "api-access"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("integrations/cursor"),
        en: en!("integrations/cursor"),
    },
    DocEntry {
        id: "integrations-claude",
        section: DocSection::Api,
        path: "/integrations/claude-desktop",
        nav_order: 7,
        related: &["integrations-mcp", "api-access"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("integrations/claude-desktop"),
        en: en!("integrations/claude-desktop"),
    },
    DocEntry {
        id: "integrations-trae",
        section: DocSection::Api,
        path: "/integrations/trae",
        nav_order: 8,
        related: &["integrations-mcp", "api-access"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("integrations/trae"),
        en: en!("integrations/trae"),
    },
    DocEntry {
        id: "integrations-workbuddy",
        section: DocSection::Api,
        path: "/integrations/workbuddy",
        nav_order: 9,
        related: &["integrations-mcp", "api-access"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("integrations/workbuddy"),
        en: en!("integrations/workbuddy"),
    },
    DocEntry {
        id: "integrations-cherry-studio",
        section: DocSection::Api,
        path: "/integrations/cherry-studio",
        nav_order: 10,
        related: &["integrations-mcp", "api-access"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("integrations/cherry-studio"),
        en: en!("integrations/cherry-studio"),
    },
    DocEntry {
        id: "integrations-chatwise",
        section: DocSection::Api,
        path: "/integrations/chatwise",
        nav_order: 11,
        related: &["integrations-mcp", "api-access"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("integrations/chatwise"),
        en: en!("integrations/chatwise"),
    },
    DocEntry {
        id: "integrations-lingma",
        section: DocSection::Api,
        path: "/integrations/lingma",
        nav_order: 12,
        related: &["integrations-mcp", "api-access"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("integrations/lingma"),
        en: en!("integrations/lingma"),
    },
    DocEntry {
        id: "integrations-kimi-code",
        section: DocSection::Api,
        path: "/integrations/kimi-code",
        nav_order: 13,
        related: &["integrations-mcp", "api-access"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("integrations/kimi-code"),
        en: en!("integrations/kimi-code"),
    },
    DocEntry {
        id: "integrations-minimax-code",
        section: DocSection::Api,
        path: "/integrations/minimax-code",
        nav_order: 14,
        related: &["integrations-mcp", "api-access"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("integrations/minimax-code"),
        en: en!("integrations/minimax-code"),
    },
    DocEntry {
        id: "integrations-qwen-code",
        section: DocSection::Api,
        path: "/integrations/qwen-code",
        nav_order: 15,
        related: &["integrations-mcp", "api-access"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("integrations/qwen-code"),
        en: en!("integrations/qwen-code"),
    },
    DocEntry {
        id: "integrations-zcode",
        section: DocSection::Api,
        path: "/integrations/zcode",
        nav_order: 16,
        related: &["integrations-mcp", "api-access"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("integrations/zcode"),
        en: en!("integrations/zcode"),
    },
    DocEntry {
        id: "integrations-deepseek-harness",
        section: DocSection::Api,
        path: "/integrations/deepseek-harness",
        nav_order: 17,
        related: &["integrations-mcp", "api-access"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("integrations/deepseek-harness"),
        en: en!("integrations/deepseek-harness"),
    },
    DocEntry {
        id: "integrations-claude-code",
        section: DocSection::Api,
        path: "/integrations/claude-code",
        nav_order: 18,
        related: &["integrations-mcp", "integrations-claude", "api-access"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("integrations/claude-code"),
        en: en!("integrations/claude-code"),
    },
    DocEntry {
        id: "integrations-windsurf",
        section: DocSection::Api,
        path: "/integrations/windsurf",
        nav_order: 19,
        related: &["integrations-mcp", "api-access"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("integrations/windsurf"),
        en: en!("integrations/windsurf"),
    },
    DocEntry {
        id: "integrations-cline",
        section: DocSection::Api,
        path: "/integrations/cline",
        nav_order: 20,
        related: &["integrations-mcp", "api-access"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("integrations/cline"),
        en: en!("integrations/cline"),
    },
    DocEntry {
        id: "integrations-codex-cli",
        section: DocSection::Api,
        path: "/integrations/codex-cli",
        nav_order: 21,
        related: &["integrations-mcp", "api-access"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("integrations/codex-cli"),
        en: en!("integrations/codex-cli"),
    },
    DocEntry {
        id: "integrations-gemini-cli",
        section: DocSection::Api,
        path: "/integrations/gemini-cli",
        nav_order: 22,
        related: &["integrations-mcp", "api-access"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("integrations/gemini-cli"),
        en: en!("integrations/gemini-cli"),
    },
    // ---- 套餐与计费 ----
    DocEntry {
        id: "how-billing-works",
        section: DocSection::Billing,
        path: "/help/billing/how-billing-works",
        nav_order: 1,
        related: &["usage", "owner-pays"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("billing/how-billing-works"),
        en: en!("billing/how-billing-works"),
    },
    DocEntry {
        id: "usage",
        section: DocSection::Billing,
        path: "/help/billing/usage",
        nav_order: 2,
        related: &["how-billing-works", "balance"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("billing/usage"),
        en: en!("billing/usage"),
    },
    // ---- 故障排查 ----
    DocEntry {
        id: "source-failed",
        section: DocSection::Troubleshoot,
        path: "/help/troubleshooting/source-failed",
        nav_order: 1,
        related: &["upload", "no-evidence"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("troubleshooting/source-failed"),
        en: en!("troubleshooting/source-failed"),
    },
    DocEntry {
        id: "no-evidence",
        section: DocSection::Troubleshoot,
        path: "/help/troubleshooting/no-evidence",
        nav_order: 2,
        related: &["upload", "citations", "blocked"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("troubleshooting/no-evidence"),
        en: en!("troubleshooting/no-evidence"),
    },
    DocEntry {
        id: "blocked",
        section: DocSection::Troubleshoot,
        path: "/help/troubleshooting/blocked",
        nav_order: 3,
        related: &["no-evidence", "owner-pays"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("troubleshooting/blocked"),
        en: en!("troubleshooting/blocked"),
    },
    DocEntry {
        id: "balance",
        section: DocSection::Troubleshoot,
        path: "/help/troubleshooting/balance",
        nav_order: 4,
        related: &["usage", "owner-pays"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("troubleshooting/balance"),
        en: en!("troubleshooting/balance"),
    },
    // ---- 参考 ----
    DocEntry {
        id: "faq",
        section: DocSection::Reference,
        path: "/help/faq",
        nav_order: 1,
        related: &["compare", "api-access"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("faq"),
        en: en!("faq"),
    },
    DocEntry {
        id: "compare",
        section: DocSection::Reference,
        path: "/help/compare",
        nav_order: 2,
        related: &["faq", "api-access"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("compare"),
        en: en!("compare"),
    },
    DocEntry {
        id: "compare-index",
        section: DocSection::Reference,
        path: "/compare",
        nav_order: 3,
        related: &["compare", "faq"],
        kind: DocKind::CollectionIndex,
        title_key: "docsHelp.compareIndex",
        zh: None,
        en: None,
    },
    DocEntry {
        id: "compare-retrieval-paradigms",
        section: DocSection::Reference,
        path: "/compare/retrieval-paradigms",
        nav_order: 10,
        related: &["compare", "compare-index", "agents-api"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("compare/retrieval-paradigms"),
        en: en!("compare/retrieval-paradigms"),
    },
    DocEntry {
        id: "compare-notion-ai",
        section: DocSection::Reference,
        path: "/compare/notion-ai",
        nav_order: 11,
        related: &["compare", "compare-index"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("compare/notion-ai"),
        en: en!("compare/notion-ai"),
    },
    DocEntry {
        id: "compare-notebooklm",
        section: DocSection::Reference,
        path: "/compare/notebooklm",
        nav_order: 12,
        related: &["compare", "compare-index"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("compare/notebooklm"),
        en: en!("compare/notebooklm"),
    },
    DocEntry {
        id: "compare-ima",
        section: DocSection::Reference,
        path: "/compare/ima",
        nav_order: 13,
        related: &["compare", "compare-index"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("compare/ima"),
        en: en!("compare/ima"),
    },
    DocEntry {
        id: "compare-obsidian-ai",
        section: DocSection::Reference,
        path: "/compare/obsidian-ai",
        nav_order: 14,
        related: &["compare", "compare-index"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("compare/obsidian-ai"),
        en: en!("compare/obsidian-ai"),
    },
    DocEntry {
        id: "scenarios-index",
        section: DocSection::Reference,
        path: "/scenarios",
        nav_order: 20,
        related: &["compare-index", "faq"],
        kind: DocKind::CollectionIndex,
        title_key: "docsHelp.scenariosIndex",
        zh: None,
        en: None,
    },
    DocEntry {
        id: "scenarios-paper-library",
        section: DocSection::Reference,
        path: "/scenarios/paper-library",
        nav_order: 21,
        related: &["scenarios-index", "agent-quickstart"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("scenarios/paper-library"),
        en: en!("scenarios/paper-library"),
    },
    DocEntry {
        id: "scenarios-public-kb-qa",
        section: DocSection::Reference,
        path: "/scenarios/public-kb-qa",
        nav_order: 22,
        related: &["scenarios-index", "owner-pays"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("scenarios/public-kb-qa"),
        en: en!("scenarios/public-kb-qa"),
    },
    DocEntry {
        id: "scenarios-agent-kb",
        section: DocSection::Reference,
        path: "/scenarios/agent-kb",
        nav_order: 23,
        related: &["scenarios-index", "agent-quickstart"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("scenarios/agent-kb"),
        en: en!("scenarios/agent-kb"),
    },
    DocEntry {
        id: "scenarios-pdf-qa",
        section: DocSection::Reference,
        path: "/scenarios/pdf-qa",
        nav_order: 24,
        related: &["scenarios-index", "scenarios-paper-library", "scenarios-public-kb-qa"],
        kind: DocKind::Article,
        title_key: "",
        zh: zh!("scenarios/pdf-qa"),
        en: en!("scenarios/pdf-qa"),
    },
    DocEntry {
        id: "release-notes",
        section: DocSection::Reference,
        path: "/help/release-notes",
        nav_order: 90,
        related: &[],
        kind: DocKind::ReleaseNotes,
        title_key: "docsHelp.releaseNotes",
        zh: None,
        en: None,
    },
];

// ---------- frontmatter ----------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocMeta {
    pub title: String,
    pub description: String,
    pub updated: String,
    /// en 文件记录所依据的 zh updated；落后即过期译文。
    pub translated_from: Option<String>,
}

/// 解析 `---` 包围的扁平 key: value frontmatter。
/// 返回 (meta, 去掉 frontmatter 的正文)；无 frontmatter 或缺必填字段返回 Err。
pub fn parse_frontmatter(src: &str) -> Result<(DocMeta, &str), &'static str> {
    let src = src.strip_prefix('\u{feff}').unwrap_or(src);
    let rest = src.strip_prefix("---").ok_or("missing frontmatter open")?;
    let rest = rest.strip_prefix('\n').unwrap_or(rest);
    let end = rest.find("\n---").ok_or("missing frontmatter close")?;
    let block = &rest[..end];
    let body = rest[end + 4..].strip_prefix('\n').unwrap_or(&rest[end + 4..]);

    let mut meta = DocMeta {
        title: String::new(),
        description: String::new(),
        updated: String::new(),
        translated_from: None,
    };
    for line in block.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Some((key, value)) = line.split_once(':') else {
            return Err("malformed frontmatter line");
        };
        let value = value.trim();
        match key.trim() {
            "title" => meta.title = value.to_string(),
            "description" => meta.description = value.to_string(),
            "updated" => meta.updated = value.to_string(),
            "translated_from" => meta.translated_from = Some(value.to_string()),
            _ => {}
        }
    }
    if meta.title.is_empty() || meta.description.is_empty() || meta.updated.is_empty() {
        return Err("missing required frontmatter field");
    }
    Ok((meta, body))
}

// ---------- 解析与查找 ----------

#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedDoc {
    pub entry: &'static DocEntry,
    pub meta: DocMeta,
    /// 实际供渲染的 locale（可能与请求不同——回退或缺译）。
    pub served_locale: UiLocale,
    /// 请求语言无对应正文，实际展示的是回退文本。
    pub missing_translation: bool,
    pub body: &'static str,
    /// en 译文相对 zh 源过期（translated_from < zh.updated）。
    pub stale_translation: bool,
}

pub fn find_by_path(path: &str) -> Option<&'static DocEntry> {
    DOCS.iter().find(|d| d.path == path)
}

pub fn find_by_id(id: &str) -> Option<&'static DocEntry> {
    DOCS.iter().find(|d| d.id == id)
}

/// 按清单顺序展开的全部文章（kind::Article 才计入翻页链）。
fn ordered_articles() -> impl Iterator<Item = &'static DocEntry> {
    let mut section_order: std::collections::HashMap<DocSection, usize> =
        std::collections::HashMap::new();
    for (i, s) in DocSection::ALL.iter().enumerate() {
        section_order.insert(*s, i);
    }
    let mut docs: Vec<&DocEntry> = DOCS
        .iter()
        .filter(|d| d.kind == DocKind::Article)
        .collect();
    docs.sort_by_key(|d| (section_order[&d.section], d.nav_order));
    docs.into_iter()
}

/// 同分区内的上一篇/下一篇。
pub fn neighbors(entry: &DocEntry) -> (Option<&'static DocEntry>, Option<&'static DocEntry>) {
    let mut prev = None;
    let mut next = None;
    let mut found = false;
    for d in ordered_articles().filter(|d| d.section == entry.section) {
        if found {
            next = Some(d);
            break;
        }
        if d.id == entry.id {
            found = true;
        } else {
            prev = Some(d);
        }
    }
    (prev, next)
}

/// 解析请求 locale 下的正文；解析失败视为内容缺陷，返回 None（测试兜底断言全量可解析）。
pub fn resolve(entry: &'static DocEntry, wanted: UiLocale) -> Option<ResolvedDoc> {
    let (source, served) = match wanted {
        UiLocale::En => match entry.en {
            Some(en) => (en, UiLocale::En),
            None => match entry.zh {
                Some(zh) => (zh, UiLocale::ZhCn),
                None => return None,
            },
        },
        UiLocale::ZhCn => match entry.zh {
            Some(zh) => (zh, UiLocale::ZhCn),
            None => match entry.en {
                Some(en) => (en, UiLocale::En),
                None => return None,
            },
        },
    };
    let (meta, body) = parse_frontmatter(source).ok()?;
    let missing = served != wanted;
    let stale = served == UiLocale::En
        && !missing
        && zh_updated(entry)
            .zip(meta.translated_from.clone())
            .is_some_and(|(zh_up, from)| from < zh_up);
    Some(ResolvedDoc {
        entry,
        meta,
        served_locale: served,
        missing_translation: missing,
        body,
        stale_translation: stale,
    })
}

fn zh_updated(entry: &DocEntry) -> Option<String> {
    let zh = entry.zh?;
    parse_frontmatter(zh).ok().map(|(m, _)| m.updated)
}

/// 请求路径 → (entry, 请求的 locale)。`/en/...` 前缀剥落后按 zh 路径查清单。
pub fn resolve_request_path(pathname: &str) -> Option<(&'static DocEntry, UiLocale)> {
    let (locale, path) = if let Some(rest) = pathname.strip_prefix("/en/") {
        (UiLocale::En, format!("/{rest}"))
    } else {
        (UiLocale::ZhCn, pathname.to_string())
    };
    let path = path.trim_end_matches('/');
    find_by_path(path).map(|e| (e, locale))
}

// ---------- 搜索 ----------

#[derive(PartialEq)]
pub struct DocSearchEntry {
    pub entry: &'static DocEntry,
    pub title: String,
    pub description: String,
    /// title+description+body 小写合并，供包含匹配。
    haystack: String,
}

fn search_index(locale: UiLocale) -> &'static [DocSearchEntry] {
    static ZH: OnceLock<Vec<DocSearchEntry>> = OnceLock::new();
    static EN: OnceLock<Vec<DocSearchEntry>> = OnceLock::new();
    let cell = if locale == UiLocale::En { &EN } else { &ZH };
    cell.get_or_init(|| {
        DOCS.iter()
            .filter(|d| d.kind == DocKind::Article)
            .filter_map(|d| {
                let r = resolve(d, locale)?;
                Some(DocSearchEntry {
                    entry: d,
                    title: r.meta.title.clone(),
                    description: r.meta.description.clone(),
                    haystack: format!("{}\n{}\n{}", r.meta.title, r.meta.description, r.body)
                        .to_lowercase(),
                })
            })
            .collect()
    })
    .as_slice()
}

/// 轻量加权匹配：标题命中 > 描述 > 正文。无打分库依赖，文章体量下线性扫足够。
pub fn search(locale: UiLocale, query: &str) -> Vec<&'static DocSearchEntry> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let mut hits: Vec<(u32, &DocSearchEntry)> = search_index(locale)
        .iter()
        .filter_map(|e| {
            let title = e.title.to_lowercase();
            let desc = e.description.to_lowercase();
            let score = if title.contains(&q) {
                3
            } else if desc.contains(&q) {
                2
            } else if e.haystack.contains(&q) {
                1
            } else {
                return None;
            };
            Some((score, e))
        })
        .collect();
    hits.sort_by(|a, b| b.0.cmp(&a.0));
    hits.into_iter().map(|(_, e)| e).collect()
}

// ---------- llms.txt ----------

/// 由清单生成 llms.txt：分区标题 + `- [title]({path}.md): description`。
/// zh 全量列出；en 只列有译文的条目（无译文的 .md 会回退 zh，列出去会误导 agent）。
pub fn llms_txt() -> String {
    let base = "https://app.contextlm.top";
    let mut out = String::with_capacity(4096);
    out.push_str("# Context OS by ContextLM\n\n");
    out.push_str(
        "> Context OS：把资料整理成可分享、可被 Agent 检索的知识库（项目）。本文件列出公开帮助文档的机器可读 Markdown 版本。\n\n",
    );
    for section in DocSection::ALL {
        let docs: Vec<&DocEntry> = ordered_articles()
            .filter(|d| d.section == *section)
            .collect();
        if docs.is_empty() {
            continue;
        }
        out.push_str(&format!(
            "## {}\n\n",
            crate::i18n::lookup(UiLocale::ZhCn, section.i18n_key())
        ));
        for d in docs {
            let Some(r) = resolve(d, UiLocale::ZhCn) else {
                continue;
            };
            out.push_str(&format!(
                "- [{}]({}{}.md): {}\n",
                r.meta.title, base, d.path, r.meta.description
            ));
        }
        out.push('\n');
    }
    out.push_str("## English\n\n");
    for section in DocSection::ALL {
        let docs: Vec<&DocEntry> = ordered_articles()
            .filter(|d| d.section == *section && d.en.is_some())
            .collect();
        if docs.is_empty() {
            continue;
        }
        out.push_str(&format!(
            "### {}\n\n",
            crate::i18n::lookup(UiLocale::En, section.i18n_key())
        ));
        for d in docs {
            let Some(r) = resolve(d, UiLocale::En) else {
                continue;
            };
            out.push_str(&format!(
                "- [{}]({}/en{}.md): {}\n",
                r.meta.title, base, d.path, r.meta.description
            ));
        }
        out.push('\n');
    }
    out
}

// ---------- robots.txt / sitemap.xml ----------

const SITE_BASE: &str = "https://app.contextlm.top";

/// 公开可索引的非文档页（文档页另由 DOCS 驱动）。应用壳、计费、邀请、
/// 登录态与功能页一律不列。
const SITEMAP_PAGES: &[&str] = &[
    "/", "/en",
    "/pricing", "/en/pricing",
    "/help", "/en/help",
    "/legal", "/en/legal",
    "/legal/terms", "/en/legal/terms",
    "/legal/privacy", "/en/legal/privacy",
    "/legal/licenses", "/en/legal/licenses",
    "/legal/licenses/project", "/en/legal/licenses/project",
    "/legal/licenses/third-party", "/en/legal/licenses/third-party",
];

/// robots.txt：全站可抓，仅屏蔽应用壳、计费、邀请与 API 子树。
/// `.md` twin 已由响应头 `x-robots-tag: noindex` 控制，无需再禁抓。
pub fn robots_txt() -> String {
    let mut out = String::with_capacity(512);
    out.push_str("User-agent: *\nAllow: /\n");
    for bot in ["GPTBot", "ClaudeBot", "PerplexityBot", "Google-Extended"] {
        out.push_str(&format!("\nUser-agent: {bot}\nAllow: /\n"));
    }
    for p in [
        "/chat", "/dashboard", "/settings", "/usage", "/shares", "/admin",
        "/invite/", "/checkout", "/topup", "/upgrade/", "/reset-password",
        "/api/", "/v1/", "/uploads/", "/webhooks/",
    ] {
        out.push_str(&format!("Disallow: {p}\n"));
    }
    out.push_str(&format!("\nSitemap: {SITE_BASE}/sitemap.xml\n"));
    out
}

/// sitemap.xml：SITEMAP_PAGES + 全部 DOCS 条目。zh 一律收 canonical 路径；
/// en 仅在有译文或非 Article 类（组件渲染、双语壳）时列出，口径同 llms.txt。
/// Article 条目带 <lastmod>（frontmatter updated）。
pub fn sitemap_xml() -> String {
    let mut out = String::with_capacity(8192);
    out.push_str(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for p in SITEMAP_PAGES {
        out.push_str(&format!("  <url><loc>{SITE_BASE}{p}</loc></url>\n"));
    }
    for demo in crate::demo_projects::DEMO_PROJECTS {
        out.push_str(&format!(
            "  <url><loc>{SITE_BASE}/shared/kb/{}</loc></url>\n",
            demo.token
        ));
    }
    for d in DOCS {
        out.push_str(&format!("  <url><loc>{SITE_BASE}{}</loc>", d.path));
        if let Some(r) = resolve(d, UiLocale::ZhCn) {
            out.push_str(&format!("<lastmod>{}</lastmod>", r.meta.updated));
        }
        out.push_str("</url>\n");
        if has_en_surface(d) {
            out.push_str(&format!("  <url><loc>{SITE_BASE}/en{}</loc></url>\n", d.path));
        }
    }
    out.push_str("</urlset>\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROHIBITED: &[&str] = &["工作区", "会员", "BYOK"];

    /// 回环地址与本地措辞只允许出现在本地 MCP 相关文档——客户端配置片段需要真实值。
    const LOCAL_ONLY_TERMS: &[&str] = &["127.0.0.1", "本地部署"];
    const LOCAL_DOCS: &[&str] = &[
        "integrations-mcp",
        "integrations-cursor",
        "integrations-claude",
        "integrations-trae",
        "integrations-workbuddy",
        "integrations-cherry-studio",
        "integrations-chatwise",
        "integrations-lingma",
        "integrations-kimi-code",
        "integrations-minimax-code",
        "integrations-qwen-code",
        "integrations-zcode",
        "integrations-claude-code",
        "integrations-windsurf",
        "integrations-cline",
        "integrations-codex-cli",
        "integrations-gemini-cli",
        "integrations-deepseek-harness",
        "agents-api",
    ];

    /// 文中允许出现的应用内路径前缀（非文档路由也合法）。
    const KNOWN_PREFIXES: &[&str] = &[
        "/help", "/integrations", "/legal", "/pricing", "/chat", "/usage",
        "/settings", "/topup", "/checkout", "/login", "/register", "/shared",
        "/dashboard", "/invite", "/api/", "/compare", "/scenarios",
    ];

    fn all_sources() -> Vec<(&'static DocEntry, UiLocale, &'static str)> {
        let mut out = Vec::new();
        for d in DOCS {
            if let Some(zh) = d.zh {
                out.push((d, UiLocale::ZhCn, zh));
            }
            if let Some(en) = d.en {
                out.push((d, UiLocale::En, en));
            }
        }
        out
    }

    #[test]
    fn paths_are_unique() {
        let mut seen = std::collections::HashSet::new();
        for d in DOCS {
            assert!(seen.insert(d.path), "duplicate doc path {}", d.path);
            assert!(d.path.starts_with('/'), "path must be absolute: {}", d.path);
        }
    }

    #[test]
    fn ids_are_unique() {
        let mut seen = std::collections::HashSet::new();
        for d in DOCS {
            assert!(seen.insert(d.id), "duplicate doc id {}", d.id);
        }
    }

    #[test]
    fn every_source_parses_frontmatter() {
        for (d, locale, src) in all_sources() {
            let (meta, body) = parse_frontmatter(src)
                .unwrap_or_else(|e| panic!("{} {:?}: {e}", d.path, locale));
            assert!(!meta.title.is_empty(), "{}: empty title", d.path);
            assert!(!body.trim().is_empty(), "{}: empty body", d.path);
        }
    }

    #[test]
    fn every_entry_resolves_in_both_locales() {
        for d in DOCS {
            match d.kind {
                DocKind::Article => {
                    assert!(d.zh.is_some() || d.en.is_some(), "{}: article needs a source", d.path);
                    assert!(resolve(d, UiLocale::ZhCn).is_some(), "{}: zh resolve failed", d.path);
                    assert!(resolve(d, UiLocale::En).is_some(), "{}: en resolve failed", d.path);
                }
                _ => assert!(!d.title_key.is_empty(), "{}: page entry needs title_key", d.path),
            }
        }
    }

    #[test]
    fn related_ids_resolve() {
        for d in DOCS {
            for id in d.related {
                assert!(find_by_id(id).is_some(), "{}: related id '{id}' missing", d.path);
            }
        }
    }

    #[test]
    fn internal_links_resolve() {
        for (d, locale, src) in all_sources() {
            let (_, body) = parse_frontmatter(src).unwrap();
            for link in extract_links(body) {
                if link.starts_with("http") || link.starts_with("mailto:") || link.starts_with('#') {
                    continue;
                }
                let path = link.split('#').next().unwrap_or("").trim_end_matches('/');
                if path.is_empty() {
                    continue;
                }
                let known = KNOWN_PREFIXES.iter().any(|p| {
                    path == p.trim_end_matches('/') || path.starts_with(&format!("{p}/"))
                });
                assert!(known, "{} {:?}: unknown internal link {}", d.path, locale, link);
                if path.starts_with("/help/") || path.starts_with("/integrations") {
                    assert!(
                        find_by_path(path).is_some() || path == "/integrations",
                        "{} {:?}: broken doc link {}", d.path, locale, link
                    );
                }
            }
        }
    }

    #[test]
    fn no_prohibited_terms() {
        for (d, locale, src) in all_sources() {
            for term in PROHIBITED {
                assert!(
                    !src.contains(term),
                    "{} {:?}: prohibited term {term}",
                    d.path, locale
                );
            }
            if !LOCAL_DOCS.contains(&d.id) {
                for term in LOCAL_ONLY_TERMS {
                    assert!(
                        !src.contains(term),
                        "{} {:?}: local-only term {term} outside local-MCP docs",
                        d.path, locale
                    );
                }
            }
        }
    }

    /// 漂移护栏：任何文档提到的 `workspace.*` / `account.*` 工具名，必须是
    /// agents.md（协议事实源）目录里已声明的名字。
    #[test]
    fn tool_names_stay_within_agents_catalog() {
        let agents = DOCS
            .iter()
            .find(|d| d.id == "agents-api")
            .expect("agents-api entry");
        let mut catalog = std::collections::HashSet::new();
        for src in [agents.zh, agents.en].into_iter().flatten() {
            catalog.extend(tool_tokens(src));
        }
        assert!(!catalog.is_empty(), "agents catalog unexpectedly empty");
        for (d, locale, src) in all_sources() {
            if d.id == "agents-api" {
                continue;
            }
            for name in tool_tokens(src) {
                assert!(
                    catalog.contains(&name),
                    "{} {:?}: tool {name} not declared in agents.md catalog",
                    d.path, locale
                );
            }
        }
    }

    fn tool_tokens(src: &str) -> Vec<String> {
        // 只认 `workspace.<name>` / `account.<name>` 形状；句末的 "account." 是普通英文词，
        // 不能当成工具名，否则任何以 account 结尾的句子都会误报。
        let mut out = Vec::new();
        for raw in src.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '.')) {
            let token = raw.trim_end_matches('.');
            let Some((namespace, name)) = token.split_once('.') else {
                continue;
            };
            if !matches!(namespace, "workspace" | "account") || name.is_empty() {
                continue;
            }
            if name.chars().all(|c| c.is_alphanumeric() || c == '_') {
                out.push(token.to_string());
            }
        }
        out
    }

    #[test]
    fn en_sources_have_no_en_prefixed_links() {
        // en 文内一律写 zh canonical 路径，由渲染器改指 /en——源文件出现 /en/ 前缀即双前缀隐患。
        for (d, _, src) in all_sources() {
            if d.en != Some(src) {
                continue;
            }
            for link in extract_links(src) {
                assert!(
                    !link.starts_with("/en/"),
                    "{}: en source must not contain /en/ links ({link})",
                    d.path
                );
            }
        }
    }

    #[test]
    fn translated_sources_record_translated_from() {
        for d in DOCS {
            if let (Some(_), Some(en)) = (d.zh, d.en) {
                let (meta, _) = parse_frontmatter(en).unwrap();
                assert!(
                    meta.translated_from.is_some(),
                    "{}: en translation lacks translated_from",
                    d.path
                );
            }
        }
    }

    #[test]
    fn nav_order_unique_within_section() {
        for section in DocSection::ALL {
            let mut seen = std::collections::HashSet::new();
            for d in DOCS.iter().filter(|d| d.section == *section) {
                assert!(seen.insert(d.nav_order), "{:?}: dup nav_order {}", section, d.nav_order);
            }
        }
    }

    /// sitemap 与页面 hreflang 必须同源：进 sitemap 的 `/en` 页要有 en 回链，
    /// 反过来也不允许声明不存在的英文镜像。
    #[test]
    fn sitemap_en_urls_match_en_surface() {
        let xml = sitemap_xml();
        for d in DOCS {
            let en_url = format!("{SITE_BASE}/en{}", d.path);
            assert_eq!(
                xml.contains(&en_url),
                has_en_surface(d),
                "{}: sitemap en url and hreflang predicate disagree",
                d.path
            );
        }
    }

    #[test]
    fn sitemap_covers_public_pages_and_docs() {
        let xml = sitemap_xml();
        for p in SITEMAP_PAGES {
            assert!(xml.contains(&format!("<loc>{SITE_BASE}{p}</loc>")), "missing {p}");
        }
        for d in DOCS {
            assert!(xml.contains(&format!("<loc>{SITE_BASE}{}</loc>", d.path)), "missing {}", d.path);
        }
        assert!(
            !xml.contains(&format!("<loc>{SITE_BASE}/chat</loc>")),
            "app shell must not be in sitemap"
        );
        assert!(!xml.contains("/api/"), "api must not be in sitemap");
    }

    #[test]
    fn robots_disallows_private_only() {
        let text = robots_txt();
        assert!(text.contains("Sitemap: https://app.contextlm.top/sitemap.xml"));
        assert!(text.contains("Disallow: /chat"));
        assert!(text.contains("Disallow: /api/"));
        assert!(!text.contains("Disallow: /help"), "public docs must stay crawlable");
        assert!(!text.contains("Disallow: /shared"), "shared links must stay crawlable");
    }

    #[test]
    fn llms_covers_every_article() {
        let text = llms_txt();
        for d in DOCS.iter().filter(|d| d.kind == DocKind::Article) {
            assert!(text.contains(&format!("{}.md", d.path)), "llms.txt missing {}", d.path);
        }
    }

    #[test]
    fn heading_anchors_unique_per_doc() {
        for (d, locale, _) in all_sources() {
            let Some(r) = resolve(d, locale) else { continue };
            let (_, toc) = markdown::render_doc_markdown_for(r.body, locale);
            let mut seen = std::collections::HashSet::new();
            for e in toc {
                assert!(seen.insert(e.id.clone()), "{} {:?}: dup anchor {}", d.path, locale, e.id);
            }
        }
    }

    fn extract_links(md: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut rest = md;
        while let Some(start) = rest.find("](") {
            let after = &rest[start + 2..];
            let Some(end) = after.find(')') else { break };
            let target = after[..end].split_whitespace().next().unwrap_or("");
            if !target.is_empty() {
                out.push(target.to_string());
            }
            rest = &after[end + 1..];
        }
        out
    }
}
