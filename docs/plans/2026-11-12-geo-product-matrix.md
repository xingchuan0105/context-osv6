# GEO 全站优化计划（2026-11-12）

执行模型：Kimi（Moonshot OpenAI 兼容端点）承担研究合成、痛点抽取、矩阵起草、正文生成；agent 负责流程驱动、来源校验、发布与验证；人守发布闸门。

## 1. 范围与事实底盘

本次覆盖的线上产品站（nginx server_name 已核实）：

| 产品 | 站点 | 形态 | llms.txt | robots 显式 AI UA |
|---|---|---|---|---|
| Context OS（主） | app.contextlm.top + contextlm.top + blog.contextlm.top | Leptos SSR + Next 品牌站 + Ghost | 200 ×3 | 品牌站/app 显式；blog 隐式 |
| Pricer | pricer.contextlm.top | 静态 | 200 | 待查 |
| 象棋残局 | canju.contextlm.top | 静态 | 200 | 待查 |
| ELO-everything | elo.contextlm.top | 静态 | 200 | 待查 |
| 点子王周报 | sparklist.contextlm.top | 静态 | 200 | 待查 |
| Why I Am Right | whyimright.contextlm.top | 静态（ why 是错误域名） | 待查 | 待查 |

未上 VPS、移出本轮：rougechess、china-economic-futures（无 vhost）；wiki.contextlm.top 归 P0 分类（非产品）。

既有资产（复用，不重建）：

- GEOHub skills：`geo-discover`（query map / opportunity map）、`geo-content`（证据线内容工件）、`geo-measure`（可见度/引用份额，吃 observation bundle）。`geo-publish` 仅 roadmap——发布走我方闸门。
- 营销管道：`content/briefs → pipelines/draft_from_brief.py（无 LLM 支架）→ prompts/draft-from-brief.md → lint_cta.py → ghost_push_draft.py（只建 draft）→ runbooks/publish-gate.md（人审）`。
- 关键词研究：`docs/research/2026-11-07-ai-knowledge-base-keyword-demand.md`。
- 外链口径统一取 `content/briefs/backlink-kit-2026-11.md`。

开工前置（需用户一次确认）：

1. ~~Kimi 凭证~~ 已验证（2026-11-12）：Codex 配置 `~/.codex/config.toml` 的 `kimi` provider 即 Kimi Code 订阅，OAuth token 由 `~/.codex/bin/kimi-code-key.sh` 输出（本地凭证自动刷新，不落新 secret）。端点 `https://api.kimi.com/coding/v1` 实测支持 `/chat/completions`（k3.1-pro 探针通过）；可用模型目录见 `~/.codex/model-catalogs/subscriptions.json`（k3.1-pro、kimi-k2.7-code、kimi-k2.6、kimi-k2.5 等）。注意：这是 Coding 订阅额度，批量生成消耗订阅配额，P3 批量前报实测 token 量。
2. 第一批走通全链路的产品：建议 **Context OS + Pricer**（一个验证 blog→Ghost 通路，一个验证卫星站静态通路），确认后开工。

## 2. P0 基线盘点（半天，agent）

- 五卫星站 robots/sitemap/og/schema 体检；blog robots 补显式 AI UA 白名单（现仅 `*` 隐式放行）。
- SSR 可引用性抽查：curl 拉关键页，统计首段直答密度、表格/FAQ 结构、事实句比例；`app.contextlm.top` 缺 `og:image`/`twitter:card` 为已知 P1 缺口，登记入表。
- 每站 llms.txt 内容评审：产品事实准确、可引用 URL 完备（尤其新内容落位后需增量更新）。
- 产出：`contextlm-marketing/docs/geo-audit-2026-11.md`（每站体检表 + 缺口分级：阻断 / 影响引用 / 打磨）。
- 闸门：7 站全覆盖，缺口分级完成。

## 3. P1 竞品与痛点研究（Kimi 联网 + agent 校验）

- 每产品：Kimi 综合竞品格局与社区痛点（5–8 个直接竞品与替代品），agent 用 curl/ego 浏览器抓取关键竞品页与社区帖核验来源 URL，输出痛点清单：每条痛点 = 描述 + 来源 + 竞品应对方式 + 我们产品的对照事实。
- 幻觉防线：coding 端点无服务端搜索（2026-11-13 实测：builtin `$web_search` 首轮可声明、回显轮 tokenization 失败）；Kimi 训练知识条目一律标 `[训练知识-待核实]`，经 agent 抓取核验的换成真实 URL，其余不进矩阵；产品能力事实以各仓 README/交接文档为准，Kimi 不得杜撰功能。
- 同步跑 GEOHub `geo-discover`：痛点清单 → 确定性 query map + opportunity map（长尾问题展开，中英分列；Context OS 出双语，卫星站中文为主）。
- 产出：`contextlm-marketing/content/briefs/geo-painpoints-<product>.md` + geo-discover artifacts。
- 闸门：每产品 ≥15 条带来源痛点；owner 核对产品对照事实。

## 4. P2 内容矩阵（Kimi 起草 + 人审）

- 结构：每产品 3–5 个支柱场景 × 4–8 篇 = 20–40 篇。每篇一张卡：
  - 目标长尾问题（来自 query map）、受众、搜索意图（信息/对比/决策）；
  - 直接答案草案（40–60 字，可引用块）；
  - 证据锚点：自家产品真实能力 / 公开数据 / 官方示例（GLP-1 对比页可作 Context OS 的引用资产）；
  - CTA（口径取 backlink-kit）、canonical、落位（blog / 产品站 use-cases 页 / 品牌站 projects 页）。
- 产出：`content/briefs/geo-matrix-<product>.md`。
- 闸门：过 `runbooks/publish-gate.md` 人审——事实一致、无未兑现承诺、无未脱敏材料。

## 5. P3 内容生产（Kimi 批量）

- 新增 `contextlm-marketing/pipelines/geo_kimi.py`：读矩阵卡 → 调 Kimi → 写母稿 Markdown → 自动跑 `lint_cta.py`。token 经 `kimi-code-key.sh` 获取（子进程调用，不写死密钥）；痛点合成与矩阵用 `k3.1-pro`，批量母稿用 `kimi-k2.5`（省订阅额度）；并发限 2，失败重试 ≤2 次并落日志。
- 新增 `contextlm-marketing/prompts/geo-draft.md` 结构约束：首段直答块；H2/H3 问题式标题；至少一张对比表或步骤表；FAQ 段（供 FAQPage schema）；数字+事实成句；品牌锚句链回 llms.txt 对应条目；中文为主，Context OS 同步出 `/en` 版。
- 节奏：首篇人工精修为模板 → 同支柱内批量 → 支柱间人审抽检（每支柱 ≥1 篇）。
- 闸门：lint PASS；抽样人审 3 篇通过。

## 6. P4 发布

- blog 内容：`ghost_push_draft.py` 只建 draft，发布按钮归人；发布后 URL 写回 `content/published/`。
- 卫星站内容：静态页 / use-cases 区块，构建发布走 `scripts/deploy-public-sites.sh`（部署前核对 DEPLOY_META 与分支——2026-11-11 事故纪律）。
- 每篇发布后：更新该站 `llms.txt` 条目（可引用 URL 增量）、确认进 sitemap。
- 索引提交：联动百度每日推送脚本；GSC 请求索引；Bing `SubmitUrlBatch` + `SubmitFeed`（POST）。
- 闸门：新 URL 200、在 sitemap、从 llms.txt 可导航。

## 7. P5 Agent 可爬取验证（半天）+ 复测

- UA 实测：`GPTBot / ClaudeBot / PerplexityBot / Google-Extended` UA 抓全部新 URL，要求 200 且正文出现在初始 HTML（非客户端渲染后才有）。
- 引用性基线（GEO 北极星）：选每产品 3 个真实问题，问 Kimi / DeepSeek / 豆包，记录是否提及或引用我方域名；结果按 geo-measure observation bundle 格式入档。
- 产出：`contextlm-marketing/docs/geo-verify-2026-11-xx.md`；T+14 天同题复测，对比引用率变化。
- 闸门：全部新 URL 过 UA 实测；基线入档。

## 8. 预算与风险

- 预算：P0 半天；P1 每产品约 1 小时（Kimi 检索+整理）；P2 每产品约 1 小时；P3 每篇 5–10 分钟生成+lint；P4 随人审节奏；P5 半天。全量 7 站约 150–250 篇，首批 2 站走通后按实测量重估。
- Kimi 费用：走 Kimi Code 订阅额度（非按次付费）：P1 每产品约 0.1–0.2M tokens，P3 每篇约 3–6K tokens，批量前报实测消耗。
- 发布权限不越界：Ghost 只建 draft；静态站发布走正式脚本。
- 边界：不碰主仓 semdex 在途改动；营销仓提交保持外科手术式；外链动作不在本计划（仍归 backlink-kit 渠道）。

