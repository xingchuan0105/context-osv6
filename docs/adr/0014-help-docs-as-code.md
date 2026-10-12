# ADR 0014: 帮助文档采用仓库内 Markdown（docs-as-code）

## Status

**Accepted** — 2026-10-12（帮助文档系统评审裁决 D1；用户回复「落成文档」，按评审推荐项落档）。

关联：设计 [`docs/design/2026-10-12-help-docs-system.md`](../design/2026-10-12-help-docs-system.md)；`PRODUCT_IA.md` 2026-10-12 修订条；ADR-0013（桌面公开面下线，帮助内容漂移的主要来源）。

## Context

帮助内容分散在五种存放方式中，全部在编译期写死：`messages.json` 句子级词条、Rust 常量结构体（中英两份）、仅中文的结构体、英文 Markdown、Rust 发行说明。改一个错字要改 Rust、重编 WASM、发版；中英漂移无法发现；集成页另需一个结构体到 Markdown 的序列化器提供 `.md` 版本；`llms.txt` 在仓库与 nginx 各有一份且已分叉，线上返回的是 nginx 内联旧文本。用户要求评估「可后台编辑、排版」的最佳实践。

## Decision

1. 帮助正文一律为仓库内 Markdown 文件，按语言成对存放于 `frontend_rust/content/help/{zh,en}/<分区>/<slug>.md`；frontmatter 记录标题、描述、文档类型、更新日期、相关文章，译文另记所依据原文的摘要。
2. 导航顺序与 URL 只在一份清单中定义；界面文字（分区名、目录、按钮）走 `messages.json`。长文不再拆成句子级词条。
3. 中文为原文（Agent API 参考以英文为原文）。缺译页面回退原文并提示，不输出该语言 hreflang。
4. HTML 页、`.md` 版本、`llms.txt`、站内搜索索引由同一份 Markdown 与清单生成；删除手写的 `assets/site/llms.txt` 与 nginx 内联副本。
5. 内容随应用构建编入产物，发布沿用正式部署脚本。

## Considered Options

- **后台 CMS**（自建编辑器加数据库，或 Strapi、Sanity、Ghost Content API）：满足「后台编辑」，但需要内容模型、草稿与发布、版本与回滚、预览、HTML 清洗、缓存失效；文档版本与代码版本脱钩，产品行为变化后文档容易滞后；SSR 依赖外部内容服务的可用性。当前只有开发者编辑文档，代价大于收益。现有 Ghost 博客继续承载编辑型长文，不承载产品帮助。
- **托管文档平台**（Mintlify、GitBook）：搜索、复制页面、`llms.txt`、多语言开箱即用，但属独立站点，与应用外观、登录状态和返回路径割裂，并带来费用与平台锁定。
- **维持 Rust 结构体**：没有迁移成本，但正是本次问题的根源。

## Consequences

- 改文字只改 Markdown，可在 Obsidian 直接编辑预览；审阅、差异与回滚由 git 提供。内容更新仍需一次发布。
- 删除 `IntegrationDoc` 等内容结构体与 `doc_to_markdown`，删除 `assets/site/llms.txt` 与 `deploy/nginx/app-contextlm.conf` 的 `location = /llms.txt` 块。
- 帮助正文编入 WASM 产物（现 br 3.7 MB，首期增量预计不足 100 KB）。**移除条件**：正文总量超过约 1 MB 时，改为仅服务端渲染正文。
- 发行说明暂留 `release_notes_page.rs`（AGENTS.md 发行说明纪律未变），只换外壳。
- **升级路径**：出现不写代码的编辑者时，在同一批 Markdown 之上加基于 git 的编辑界面；不引入数据库 CMS 作为第二事实源。
