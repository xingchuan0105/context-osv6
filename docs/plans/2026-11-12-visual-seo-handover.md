# 视觉改版、官方示例与 SEO/GEO 交接（2026-11-12）

面向接手的工程师/agent。读完应能：验证线上现状、改视觉不破坏闸门、继续 SEO 运营、知道哪些坑踩过。

## 1. 一句话状态

应用端、品牌站、三个卫星站与博客主题已统一到 **White AI Workspace**；官方公开示例替换为 **GLP-1 减重研究对比（30 篇 CC BY 论文）**；Google/Bing/百度均已提交，百度因**无 ICP 备案**索引为 0、sitemap 配额为 0。

## 2. 现行视觉与事实源

| 事实 | 位置 |
|---|---|
| 视觉规范（Canonical） | `docs/design/STYLE_BASELINE.md` |
| 实施方向 | `docs/design/2026-11-10-white-ai-workspace-visual-direction.md` |
| 令牌源 | `packages/cos-tokens/tokens.css` → App 副本 `frontend_rust/style/design-tokens.css` |
| 样式入口 | `frontend_rust/assets/style/app.css`（@import 17 个分片） |
| 硬闸门 | `frontend_rust/crates/web-ui/tests/style_baseline_guard.rs`（6 个测试：令牌契约、首页材质禁言、按钮类名、悬空变量、视觉地板、White AI Workspace 令牌值/暗色快照） |
| 图标/按钮构件 | `frontend_rust/crates/web-ui/src/components/ui/cos.rs`（`CosButton`/`CosIconButton`） |
| 官方示例白名单 | `frontend_rust/crates/web-ui/src/demo_projects.rs` |

关键取值（与规范字面值的偏差都已写在令牌注释里）：

- `--cta-background` = `--accent-strong`（#d04200，白字 4.71:1）；裸 #f54e00 白字 3.52:1，会击穿 axe。
- `--subtle-foreground` = `220 5% 46%`（4.74:1）；规范字面 48% 实测 4.43:1。
- 暗色令牌**未改**，由守卫快照锁死。

## 3. 各仓提交与线上版本

| 仓库 | 最近提交 | 说明 |
|---|---|---|
| `context-osv6`（应用端） | `538a3d22` | 视觉基座、认证、聊天空态、首页去纸化、工作台表面、定价/帮助/404、示例与 SEO |
| `context-os-landing` | `ca5347c` | 白化 + 全能定位 + 项目页 + 登录入口 + GLP-1 示例入口；`main` 即已发布版本 |
| `whyiamright` | `8abbf04` | 白化、输入框、页脚 |
| `cchess` | `aa7edd5` | 面板白卡、移动端导航、CTA 令牌 |
| `context-os-theme` | 未提交（由 `/home/chuan` 仓库跟踪） | `brand.css`/`tokens.css` 已发布，源码仍在工作区 |

线上部署记录：

- 应用端 `frontend_rev=538a3d22`，`2026-11-12T08:51:16Z`
- 品牌站 `landing_site_rev=ca5347c`，`2026-11-12T08:34:14Z`
- 博客主题 `brand.css` 由 `scripts/deploy-blog-theme-css.sh` 发布，含 `tokens.css?v=<hash>` 版本化 import

## 4. 应用端改了什么

- 认证：`AuthShell` 桌面「左叙事 + 右表单」、手机仅品牌头；密码框不再显示伪装的 `••••••••` 占位。
- 聊天空态：项目 · 资料数 · 模式；三条示例问题；**资料预览列表**（点击打开预览）；输入框钉底；免责说明。
- 工作台表面：页面浅灰、主区与资料面板白色圆角卡片（对齐 Gemini Notebook 的层次；参考截图 `C:/Users/xingc/ego-shots/notebooklm-inside-20261112.png`）。
- 首页：删除 Cream 截图，改为真实问答文字证据；语料带 285 → 30 篇。
- 定价：套餐说明中文化（后端 `description_zh`）、去掉重复周期；帮助首页只保留一个搜索框；404 页补动作；移动端品牌链接可访问名。

## 5. 官方示例（唯一）

| 项 | 值 |
|---|---|
| 工作区 | `7a701ca9-312c-4409-b635-f403fa042713` |
| 公开链接 | `https://app.contextlm.top/shared/kb/744c1a25-2e83-4661-b92f-8af1ea1860e2` |
| 语料 | 30 篇欧洲 PMC 开放获取、CC BY，全文转 Markdown |
| 语料清单 | `docs/plans/2026-11-12-paper-comparison-demo.md`；本地包 `/home/chuan/glp1-demo-corpus.tgz` |
| 入库方式 | MCP workspace 工具：`create_upload` → PUT → `complete_upload` → 轮询 `document_status` |
| 检索验证 | 「停药后反弹多少」→ 11.6 个百分点、9 条引用，与原文一致 |

- 页面已可索引：`demo_projects.rs` 白名单 → 不输出 noindex、进 sitemap、SSR 输出标题/摘要/资料数、带 `Dataset` JSON-LD。
- 任意用户分享仍 `noindex`（UGC 取舍），不要放开。
- 旧的两个 Ontology 示例已从白名单移除（自动退回 noindex），如要下线公开链接需所有者在分享中心删除。

## 6. SEO / GEO 现状

- **Google（GSC，属性 `sc-domain:contextlm.top`）**：已请求 7 条 URL 编入索引（示例、应用首页、5 个项目页）；`contextlm.top` 已收录；两个 sitemap 已重提（品牌站此前只发现 2 页，现为 14 页）。
- **Bing**：URL 批量（品牌站 14、应用站 6）与两个 sitemap（`SubmitFeed` POST）均返回成功；品牌站上次抓取 2026-10-24，示例页首次被发现；应用站暂无展现。
- **百度**：索引量近 30 天为 **0**，`site:` 无结果；**sitemap 配额 0**（页面提示需填 ICP 主体备案号）；普通收录 API 可用并已推送 8 条（品牌站，remain 2）+ 4 条（应用站，remain 6）。`Baiduspider` UA 实测首页/示例 200，未被 Cloudflare 拦截。
- 结论：百度是**配额问题**，不是抓取问题；有无备案决定后续速度。

## 7. 事故复盘（必须知道的坑）

**2026-11-11 品牌站误发布**：`main` 落后于线上实际使用的 `evidence-studio-20261110` 分支，部署脚本按工作区当前分支构建，导致线上旧 slogan 回归、6 个 `/projects/*` 变 404 约 4 小时。

- 处置：从 `d3cad27` 重建恢复；把白化移植到该分支；`main` 现指向已发布设计（`ca5347c`）；旧 `main` 保留为 `main-pre-white-port`。
- 纪律（已写入 `docs/agent/wsl-services.md`）：**部署静态站前必须核对** `/var/www/<site>/DEPLOY_META.json`、nginx 访问日志与全部分支；`deploy-public-sites.sh` 只发布目录内容，不认分支。

## 8. 未完成与风险

1. **百度 ICP 备案**：未填 → sitemap 配额 0。有备案号就填，没有则只能每日推送。
2. **每日 URL 推送未自动化**：目前手动跑 API（每站约 10 条/天）。可加脚本：发布后按配额截断推送新 URL。
3. **博客主题源码未提交**：`/home/chuan` 仓库工作区，样式与模板改动需有人接管提交。
4. **`/tmp/landing-restore` 工作树**：`white-ai-workspace` 分支的临时 worktree，可 `git worktree remove` 清理。
5. **百度抓取诊断滑块**：需人手动过一次；技术可达性已用 UA 验证，可跳过。
6. **视觉基线截图**：应用端三张基线已随改版重录；品牌站无截图基线，靠人工与 axe。

## 9. 接手第一小时 checklist

```bash
# 视觉闸门（必须绿）
cd frontend_rust && cargo test -p web-ui --test style_baseline_guard
# 关键浏览器测试（需本地 server + fixture）
cd frontend_rust/tests/browser && npx playwright test home-journey.spec.ts auth-settings-journey.spec.ts composer-layout.spec.ts a11y.spec.ts

# 线上抽查
curl -sI https://app.contextlm.top/ | head -1
curl -s https://app.contextlm.top/shared/kb/744c1a25-2e83-4661-b92f-8af1ea1860e2 | grep -o '"@type":"Dataset"'
curl -s https://app.contextlm.top/sitemap.xml | grep -c shared/kb
curl -s https://contextlm.top/ | grep -o '项目，装下你的全部知识工作' | head -1
```

- 部署：应用 `bash scripts/deploy-frontend.sh`；静态站 `bash scripts/deploy-public-sites.sh landing|why|canju`；博客样式 `bash scripts/deploy-blog-theme-css.sh`（`DRY_RUN=1` 先看 diff）。
- 百度推送：`http://data.zz.baidu.com/urls?site=<domain>&token=<BAIDU_PUSH_TOKEN>`，body 每行一条；注意 `site` 用裸域名（带 https:// 会 `site init fail`）。
- Bing 推送：`SubmitUrlBatch` JSON；sitemap 用 **POST `SubmitFeed`**（GET 会 404）。
