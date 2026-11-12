# 论文对比示例：GLP-1 减重研究（2026-11-12）

## 为什么是它

- 需求最广：减重是长期高频话题，用户会直接问“差多少、反弹吗、副作用大吗”；
- 对比天然成立：同一批论文里有 STEP 1/5、SELECT、SURMOUNT、真实世界队列与 meta 分析，
  方法、样本量、终点、结论差异都能逐条对照；
- 语料合规：全部取自 Europe PMC 开放获取、许可为 CC BY 的论文，
  可再分发（保留出处与许可声明）；
- 与产品能力匹配：回答必须回到原文段落，正好展示引用核对。

## 语料

- 数量：30 篇；总量约 1.15M 字符（≈1.1MB 纯文本）；
- 形式：JATS 全文转 Markdown（标题/摘要/章节/段落），每篇带 Source 与 License 头；
- 存放：`/tmp/glp1-demo/*.md` + `manifest.json`（可重跑生成）；
- 文件名：`年份-标题.md`，人类可读。

| # | 年份 | 标题 | PMCID | 许可 |
|---|---|---|---|---|
| 1 | 2022 | Weight regain and cardiometabolic effects after withdrawal of semaglutide: The STEP 1 tr | PMC9542252 | CC BY |
| 2 | 2022 | Two-year effects of semaglutide in adults with overweight or obesity: the STEP 5 trial. | PMC9556320 | CC BY |
| 3 | 2023 | Tirzepatide after intensive lifestyle intervention in adults with overweight or obesity: | PMC10667099 | CC BY |
| 4 | 2024 | Long-term weight loss effects of semaglutide in obesity without diabetes in the SELECT t | PMC11271387 | CC BY |
| 5 | 2023 | Emerging Role of GLP-1 Agonists in Obesity: A Comprehensive Review of Randomised Control | PMC10341852 | CC BY |
| 6 | 2023 | Semaglutide in HFpEF across obesity class and by body weight reduction: a prespecified a | PMC10504076 | CC BY |
| 7 | 2024 | Long-term kidney outcomes of semaglutide in obesity and cardiovascular disease in the SE | PMC11271413 | CC BY |
| 8 | 2022 | Weight Loss Outcomes Associated With Semaglutide Treatment for Patients With Overweight  | PMC9486455 | CC BY |
| 9 | 2024 | A GIPR antagonist conjugated to GLP-1 analogues promotes weight loss with improved metab | PMC10896721 | CC BY |
| 10 | 2022 | Tirzepatide, a New Era of Dual-Targeted Treatment for Diabetes and Obesity: A Mini-Revie | PMC9268041 | CC BY |
| 11 | 2025 | Effects of tirzepatide on circulatory overload and end-organ damage in heart failure wit | PMC11835708 | CC BY |
| 12 | 2023 | Semaglutide and Tirzepatide reduce alcohol consumption in individuals with obesity. | PMC10684505 | CC BY |
| 13 | 2025 | Nutritional priorities to support GLP-1 therapy for obesity: A joint Advisory from the A | PMC12304835 | CC BY |
| 14 | 2025 | Proteomic changes upon treatment with semaglutide in individuals with obesity. | PMC11750704 | CC BY |
| 15 | 2023 | Effects of once-weekly semaglutide 2.4 mg on C-reactive protein in adults with overweigh | PMC9713290 | CC BY |
| 16 | 2024 | Semaglutide and diuretic use in obesity-related heart failure with preserved ejection fr | PMC11400859 | CC BY |
| 17 | 2021 | Striking the Balance: GLP-1/Glucagon Co-Agonism as a Treatment Strategy for Obesity. | PMC8457634 | CC BY |
| 18 | 2022 | The Potential of Semaglutide Once-Weekly in Patients Without Type 2 Diabetes with Weight | PMC9532334 | CC BY |
| 19 | 2025 | Tirzepatide on ingestive behavior in adults with overweight or obesity: a randomized 6-w | PMC12443625 | CC BY |
| 20 | 2024 | Semaglutide vs Endoscopic Sleeve Gastroplasty for Weight Loss. | PMC11015347 | CC BY |
| 21 | 2023 | Safety issues of tirzepatide (pancreatitis and gallbladder or biliary disease) in type 2 | PMC10613702 | CC BY |
| 22 | 2024 | One-Year Weight Reduction With Semaglutide or Liraglutide in Clinical Practice. | PMC11400221 | CC BY |
| 23 | 2022 | Efficacy and safety of semaglutide on weight loss in obese or overweight patients withou | PMC9515581 | CC BY |
| 24 | 2025 | Post metabolic bariatric surgery weight regain: the importance of GLP-1 levels. | PMC11971041 | CC BY |
| 25 | 2026 | Bimagrumab plus semaglutide alone or in combination for the treatment of obesity: a rand | PMC13004672 | CC BY |
| 26 | 2024 | Efficacy and safety of once-weekly tirzepatide for weight management compared to placebo | PMC11445313 | CC BY |
| 27 | 2024 | The discovery and development of GLP-1 based drugs that have revolutionized the treatmen | PMC11441540 | CC BY |
| 28 | 2024 | Assessment of Thyroid Carcinogenic Risk and Safety Profile of GLP1-RA Semaglutide (Ozemp | PMC11050669 | CC BY |
| 29 | 2023 | Semaglutide Treatment of Excessive Body Weight in Obese PCOS Patients Unresponsive to Li | PMC10531549 | CC BY |
| 30 | 2026 | Impact of Semaglutide on fat mass, lean mass and muscle function in patients with obesit | PMC12673431 | CC BY |

## 示例问题（首屏三条展示）

1. 司美格鲁肽 2.4mg 与替尔泊肽 15mg 的减重幅度差多少？
2. 停用司美格鲁肽后，体重会反弹多少？
3. 这些研究里常见的不良反应和停药率是多少？
4. 对心血管结局（MACE）和心衰症状有什么影响？
5. 同时配合运动或营养干预，效果比单用药好多少？

## 项目文案

- 标题：GLP-1 减重研究对比（司美格鲁肽 / 替尔泊肽）
- 描述：30 篇开放获取研究，覆盖 STEP 1/5、SELECT、SURMOUNT 与真实世界队列；
  对比减重幅度、停药反弹、心血管结局与不良反应，回答逐条标注原文引用。
- 合规声明：资料来自公开论文，仅作研究对比，不构成医疗建议。

## 落地步骤

1. 用工作区 API Key 创建项目并上传 30 份 Markdown（`/api/v1/documents` 或 MCP `ingest`）；
2. 等待解析完成，检查引用定位；
3. 发布公开链接，记录 token；
4. 把 token 写入 `frontend_rust/crates/web-ui/src/demo_projects.rs`（替换两个 Ontology 示例），
   sitemap 与 SSR 摘要自动跟随；
5. 更新应用首页与品牌站指向新示例（当前 hero 截图与「打开公开示例」按钮）；
6. 下线旧的两个 Ontology 示例。

## 阻塞项

创建项目与上传需要工作区 API Key（分享中心 → API Key），或一个可登录的演示账号；
本机 `.env` 里没有可用的工作区 Key，需要用户提供。
