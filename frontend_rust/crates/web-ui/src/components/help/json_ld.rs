use leptos::prelude::*;
use serde_json::json;

/// GEO 结构化数据（对齐 Next organization-jsonld / software-application-jsonld / faq-page-jsonld）。
/// script 正文用 inner_html 注入原始 JSON，避免文本转义破坏 JSON-LD。

fn script(json: String) -> AnyView {
    view! { <script type="application/ld+json" inner_html=json></script> }.into_any()
}

/// Organization + WebSite 实体标注。locale: "zh" | "en"。
#[component]
pub fn OrganizationJsonLd(locale: &'static str) -> impl IntoView {
    let language = if locale == "en" { "en" } else { "zh-CN" };
    let org = json!({
        "@context": "https://schema.org",
        "@type": "Organization",
        "name": "ContextLM",
        "alternateName": "Context OS",
        "url": "https://contextlm.top/",
        "sameAs": [
            "https://github.com/xingchuan0105",
            "https://x.com/cHuaNXiNg105",
            "https://blog.contextlm.top/",
            "https://app.contextlm.top/",
        ],
    });
    let website = json!({
        "@context": "https://schema.org",
        "@type": "WebSite",
        "name": "Context OS",
        "url": "https://app.contextlm.top/",
        "inLanguage": language,
        "publisher": {
            "@type": "Organization",
            "name": "ContextLM",
            "url": "https://contextlm.top/",
        },
    });
    view! {
        {script(org.to_string())}
        {script(website.to_string())}
    }
}

/// SoftwareApplication 实体标注。locale: "zh" | "en"。
#[component]
pub fn SoftwareApplicationJsonLd(locale: &'static str) -> impl IntoView {
    let (in_language, description, author_name, offer_note) = if locale == "en" {
        (
            "en",
            "Personal knowledge base software: ingest private documents for cited Q&A with page numbers on PDFs, share public links for guest questions without sign-in, and connect external agents. A ContextLM product.",
            "Xing Chuan",
            "Free account registration; wallet balance pay-as-you-go",
        )
    } else {
        (
            "zh-CN",
            "个人 AI 知识库软件：导入私有资料直接提问，答案附带原文出处（PDF 附页码）；支持免登录公开链接分享与外部 Agent 接入，钱包余额按量计费。ContextLM 旗下产品。",
            "邢川",
            "免费注册；钱包充值按量计费",
        )
    };
    let payload = json!({
        "@context": "https://schema.org",
        "@type": "SoftwareApplication",
        "name": "Context OS",
        "applicationCategory": "BusinessApplication",
        "operatingSystem": "Web",
        "url": "https://app.contextlm.top/",
        "inLanguage": in_language,
        "description": description,
        "publisher": {
            "@type": "Organization",
            "name": "ContextLM",
            "url": "https://contextlm.top/",
        },
        "author": {
            "@type": "Person",
            "name": author_name,
            "url": "https://contextlm.top/#studio",
        },
        "offers": {
            "@type": "Offer",
            "price": "0",
            "priceCurrency": "CNY",
            "description": offer_note,
        },
    });
    script(payload.to_string())
}

/// 从 FAQ Markdown 提取「**问题** 整行 + 后续正文段」的问答对。
/// 与页面可见内容同源，避免 ld+json 与正文漂移。只认整行加粗——段内 `**` 不算问题。
pub fn parse_faq_items(body: &str) -> Vec<(String, String)> {
    let mut items = Vec::new();
    let mut lines = body.lines().peekable();
    while let Some(raw) = lines.next() {
        let line = raw.trim();
        let question = line
            .strip_prefix("**")
            .and_then(|l| l.strip_suffix("**"))
            .map(str::trim)
            .filter(|q| !q.is_empty());
        let Some(question) = question else { continue };
        let mut answer = String::new();
        while let Some(next) = lines.peek() {
            let next = next.trim();
            if next.is_empty() {
                lines.next();
                break;
            }
            if !answer.is_empty() {
                answer.push(' ');
            }
            answer.push_str(next);
            lines.next();
        }
        let answer = strip_inline_md(&answer);
        if !answer.is_empty() {
            items.push((strip_inline_md(question), answer));
        }
    }
    items
}

/// 去掉答案里的行内 Markdown：`[文字](url)` → `文字`，`**…**`/`` `…` `` → 原文。
fn strip_inline_md(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('[') {
        let Some(mid) = rest[start..].find("](").map(|i| start + i) else {
            break;
        };
        let Some(end) = rest[mid + 2..].find(')').map(|i| mid + 2 + i) else {
            break;
        };
        out.push_str(&rest[..start]);
        out.push_str(&rest[start + 1..mid]);
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    out.replace("**", "").replace('`', "")
}

/// FAQPage 结构化数据（与页面可见问答同源）。
#[component]
pub fn FaqPageJsonLd(items: Vec<(String, String)>, locale: &'static str) -> impl IntoView {
    let main_entity: Vec<_> = items
        .into_iter()
        .map(|(question, answer)| {
            json!({
                "@type": "Question",
                "name": question,
                "acceptedAnswer": {
                    "@type": "Answer",
                    "text": answer,
                },
            })
        })
        .collect();
    let payload = json!({
        "@context": "https://schema.org",
        "@type": "FAQPage",
        "inLanguage": locale,
        "mainEntity": main_entity,
    });
    script(payload.to_string())
}

/// TechArticle 结构化数据：文章页携带 dateModified/publisher 等
/// freshness 与 authority 信号（GEO 依据由 JSON-LD 承载，设计 §6.3）。
#[component]
pub fn TechArticleJsonLd(
    title: String,
    description: String,
    date_modified: String,
    canonical_path: String,
    locale: &'static str,
) -> impl IntoView {
    let language = if locale == "en" { "en" } else { "zh-CN" };
    let payload = json!({
        "@context": "https://schema.org",
        "@type": "TechArticle",
        "headline": title,
        "description": description,
        "dateModified": date_modified,
        "inLanguage": language,
        "mainEntityOfPage": {
            "@type": "WebPage",
            "@id": format!("https://app.contextlm.top{canonical_path}"),
        },
        "author": {
            "@type": "Organization",
            "name": "ContextLM",
            "url": "https://contextlm.top/",
        },
        "publisher": {
            "@type": "Organization",
            "name": "ContextLM",
            "url": "https://contextlm.top/",
        },
    });
    script(payload.to_string())
}

#[cfg(test)]
mod tests {
    use super::parse_faq_items;

    #[test]
    fn faq_items_come_from_boldline_plus_paragraph() {
        let body = "## 分组\n\n**甲问题？**\n甲答案见[链接](/help/x)。\n\n段内 **加粗** 不算问题。\n\n**乙问题？**\n乙答案。\n";
        let items = parse_faq_items(body);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].0, "甲问题？");
        assert_eq!(items[0].1, "甲答案见链接。");
        assert_eq!(items[1], ("乙问题？".to_string(), "乙答案。".to_string()));
    }

    #[test]
    fn faq_items_skip_answerless_questions() {
        assert!(parse_faq_items("**无答**\n\n正文。").is_empty());
    }
}
