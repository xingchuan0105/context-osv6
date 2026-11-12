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

pub const DEMO_PROJECTS: &[DemoProject] = &[DemoProject {
    token: "744c1a25-2e83-4661-b92f-8af1ea1860e2",
    title_zh: "GLP-1 减重研究对比",
    title_en: "GLP-1 weight-loss research comparison",
    description_zh: "30 篇开放获取研究，覆盖 STEP 1/5、SELECT、SURMOUNT 与真实世界队列；对比减重幅度、停药反弹、心血管结局与不良反应，回答逐条标注原文引用。资料来自公开论文，仅作研究对比，不构成医疗建议。",
    description_en: "30 open-access studies covering STEP 1/5, SELECT, SURMOUNT and real-world cohorts: weight-loss magnitude, regain after stopping, cardiovascular outcomes and adverse events, each answer cited to the source text. Public papers only; research comparison, not medical advice.",
    sources: 30,
}];

pub fn find(token: &str) -> Option<&'static DemoProject> {
    DEMO_PROJECTS.iter().find(|d| d.token == token)
}
