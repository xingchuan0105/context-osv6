use web_ui::i18n::{UiLocale, catalog_has, catalog_len, interpolate, lookup};

#[test]
fn catalog_is_full_and_covers_product_keys() {
    assert!(catalog_len() > 1500, "expected Next+extras catalog, got {}", catalog_len());
    for key in [
        "pricingTitle",
        "authLoginTitle",
        "chat.newConversation",
        "workspaceSend",
        "dashboardAccountLink",
        "settings.appearance.localeLabel",
        "workspaceLanguageChinese",
        "workspaceLanguageEnglish",
        "notFound.title",
        "chat.modeLineNoSessionFiles",
    ] {
        assert!(catalog_has(key), "missing {key}");
    }
}

#[test]
fn lookup_switches_locale_and_interpolates() {
    assert_eq!(lookup(UiLocale::ZhCn, "workspaceSend"), "发送");
    assert_eq!(lookup(UiLocale::En, "workspaceSend"), "Send");
    assert_eq!(
        interpolate(&lookup(UiLocale::En, "nav.backToContext"), &[("label", "Chat")]),
        "← Back to Chat"
    );
    assert_eq!(lookup(UiLocale::En, "missing.key"), "missing.key");
}

#[test]
fn locale_parse_normalizes_zh_default() {
    assert_eq!(UiLocale::parse("en").as_str(), "en");
    assert_eq!(UiLocale::parse("zh-CN").as_str(), "zh-CN");
    assert_eq!(UiLocale::parse("zh").as_str(), "zh-CN");
}

/// PRODUCT_IA §6 受控词表（2026-09-29）：容器=项目、文件=资料、订阅=套餐、
/// 产品名 `Context OS`。中文界面值禁止出现停用词；`home.seo*` 营销键
/// 允许品类词「知识库」（对外品类名，非应用内容器名）。
#[test]
fn catalog_has_no_banned_terms() {
    const BANNED_ZH: &[&str] = &["工作区", "知识库", "资料库", "工作台", "会员", "Context-OS", "承接"];
    const BANNED_EN_WORD: &[&str] = &["workspace", "membership", "Dashboard"];

    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("i18n/messages.json");
    let raw = std::fs::read_to_string(&path).unwrap();
    let json: serde_json::Map<String, serde_json::Value> =
        serde_json::from_str(&raw).expect("messages.json parses");

    let mut violations = Vec::new();
    for (key, entry) in &json {
        let zh = entry["zh"].as_str().unwrap_or_default();
        let en = entry["en"].as_str().unwrap_or_default();
        for term in BANNED_ZH {
            // 对外品类名「知识库」放行：公开站的 SEO 文案与帮助文档的整合/场景标题
            // 描述的是可检索语料这一品类，不是应用内的容器命名。
            if *term == "知识库" && (key.starts_with("home.seo") || key.starts_with("docsHelp.")) {
                continue;
            }
            if zh.contains(term) {
                violations.push(format!("{key} zh contains banned term {term}: {zh}"));
            }
        }
        // Context-OS 大小写敏感：CLI 二进制 context-os/context-os-mcp 是外部契约，放行
        if en.contains("Context-OS") {
            violations.push(format!("{key} en contains banned term Context-OS: {en}"));
        }
        for term in BANNED_EN_WORD {
            // en 侧用词边界：模板参数 {workspace} 与 API 标识符 workspace.* / workspace_* 放行
            let mut guarded = en.replace("{workspace}", "");
            for cap in regex_lite::Regex::new(r"workspace[._][A-Za-z_*]+").unwrap().find_iter(&en) {
                guarded = guarded.replace(cap.as_str(), "");
            }
            let lower = guarded.to_lowercase();
            if lower.contains(&term.to_lowercase()) {
                violations.push(format!("{key} en contains banned term {term}: {en}"));
            }
        }
    }
    assert!(violations.is_empty(), "banned terms in catalog:\n{}", violations.join("\n"));
}
