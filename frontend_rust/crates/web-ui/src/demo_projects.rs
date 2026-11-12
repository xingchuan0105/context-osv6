//! 官方公开示例项目：允许索引并由 SSR 输出可读摘要。
//!
//! 任意的用户分享仍是 `noindex`（UGC 可能薄、重复）；只有这里列出的
//! 官方示例参与索引，供搜索与 Agent 在不执行 JS 的情况下读到项目事实。

#[derive(Clone, Copy)]
pub struct DemoProject {
    pub token: &'static str,
    pub title_zh: &'static str,
    pub title_en: &'static str,
    pub description_zh: &'static str,
    pub description_en: &'static str,
    pub sources: usize,
}

pub const DEMO_PROJECTS: &[DemoProject] = &[
    DemoProject {
        token: "6a2d1cb1-61a5-48ee-b072-5d71a3ff771f",
        title_zh: "Ontology 教学/工程实践",
        title_en: "Ontology: teaching and engineering practice",
        description_zh: "以 Microsoft Ontology Playground、Keet 教材与 Palantir 平台三条资料线，演示回答如何逐条回到原文引用。",
        description_en: "Microsoft Ontology Playground, Keet's courseware and the Palantir platform, showing how every answer returns to its cited source.",
        sources: 85,
    },
    DemoProject {
        token: "db5ce973-a03c-4049-84f1-94900051156a",
        title_zh: "ontology 工程实践深库",
        title_en: "Ontology engineering corpus",
        description_zh: "285 篇工程实践语料，用于检查大规模语料下的检索覆盖与引用密度。",
        description_en: "285 engineering sources for checking retrieval coverage and citation density on a large corpus.",
        sources: 285,
    },
];

pub fn find(token: &str) -> Option<&'static DemoProject> {
    DEMO_PROJECTS.iter().find(|d| d.token == token)
}
