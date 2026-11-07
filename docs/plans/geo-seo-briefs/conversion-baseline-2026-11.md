# 流量与转化基线（W0 · 2026-11-06）

**状态**：W0 记录，Release A 的前置输入
**口径**：`docs/plans/2026-11-06-traffic-conversion-plan`（见会话计划）§4；未取得 GSC 数据，按 G0 分支执行
**结论摘要**：注册链路存在 P0 契约漂移（Web 注册必然失败）；GSC 与生产漏斗均缺数据，SEO 效果验证暂停，Release A 照常上线

---

## 1. G0 分支：Search Console 不可用

最近一次 GSC 目录基线（`gsc-directory-baseline-2026-10.md`）的 I3 四项指标仍为空，等待用户导出 Landing Page 报告；本环境无 GSC 访问权限，仓库内也没有导出文件。

因此按 G0 分支处理：

- **继续**：Release A（注册契约、首触归因、认证语言、桌面 301）。
- **暂停**：Agent API 双语 canonical 调整（B2 §7.3 末条）、批量收录验证、SEO 效果归因。
- **不得宣称**：任何"收录率提升""SEO 已见效"的结论。后续只能以公开技术检查（状态码 / canonical / hreflang / noindex）作实施验收。

**用户动作**：在 GSC 导出最近 28 / 90 天的查询、页面、主机、国家、设备报告，以及「未编入索引」各原因的数量与示例 URL，填入 `gsc-directory-baseline-2026-10.md` 的三张表。

---

## 2. 注册契约漂移（已定位并修复）

### 现象

后端 `POST /api/auth/register` 要求 `terms_version`、`privacy_version` 非空并等于当前发布版本，否则返回 400 `consent_required`；而浏览器端从不发送这两个字段。

### 证据

| 位置 | 事实 |
|---|---|
| `avrag-rs/crates/transport-http/src/lib_impl/auth_primary.rs` | 缺任一版本 → `consent_required`；版本不匹配 → `invalid_terms_version` / `invalid_privacy_version` |
| `avrag-rs/crates/app-core/src/legal_versions.rs` | 发布版本 `2026-06-13`（terms / privacy 同版） |
| `contracts/src/auth.rs`（修复前） | `RegisterRequest` 只有 email / password / full_name |
| `frontend_rust/crates/web-sdk/src/browser_auth.rs`（修复前） | 只序列化上述三个字段 |
| `frontend_rust/` | 全仓无 `terms_version` 字样 |

### 影响

- Web 注册表单在勾选同意后仍必然失败，错误文案落成「注册失败」而不是可操作的「请重新同意条款」。
- 注册页没有消费勾选框状态到请求，`consent` 只是前端校验；后端因此永远收不到法律版本。
- 注册页也没有处理 `?next=`，登录页→注册页的跳转丢失目标。

### 修复（Release A / A2）

- `contracts::auth::RegisterRequest` 补 `terms_version`、`privacy_version`、`referral_code`、`marketing`；新增共享 `RegisterMarketing`，后端删除本地重复定义并改用 `#[serde(flatten)]` 包裹公共字段，`local`（本地单用户部署开关）仍留在后端内部。
- 注册页用法律页既有版本常量填两个版本号，不再另存一份日期。
- 版本字段在类型上保持 `Option<String>`：缺字段仍返回可操作的 `consent_required`（400），而不是反序列化 422。

---

## 3. 转化漏斗数据可得性

本地 `DATABASE_URL` 指向的库是**测试夹具，不是生产数据**，不能作为转化基线：

- `product_events` 现有 18,669 行，近 90 天 `user_registered` 202 条，但 `email_domain` 99% 是 `example.test` / `example.invalid` / `example.com` 等测试域。
- 近 90 天 `user_registered` 事件 **0 条带 `utm_source` / `landing_path` / `referrer`**，metadata 只有 `email_domain` —— 与"前端从不发送 marketing"一致。
- `daily_product_metrics` 只有 1 行（2026-09-04，全 0），`avrag-rs/.env` 中 `ANALYTICS_ROLLUP_ENABLED=false`。

事件本身在采集（`document_upload_completed` 302、`chat_completed` 217、`share_link_created` 47 等近 90 天计数正常），缺的是**归因字段**与**汇总任务**。

### 待办（运维 / 用户动作，不在本次代码改动内）

1. 生产环境确认 `ANALYTICS_ROLLUP_ENABLED` 是否为 true；若否，按 `docs/agent/wsl-services.md` 经正式配置开启既有 rollup，**不新建第二套事件系统**。
2. 生产库只读聚合近 90 天：公开页访问 → 注册 → 建项目 → 上传成功 → 首次 `chat_completed` 且 `citation_count > 0` → 分享 / 充值 / 付费。不得导出邮箱、用户 ID、IP、请求体或凭证。
3. 区分四种情况：无转化 / 样本太小 / 事件未采集 / 来源无法归因。归因字段上线后需等第一批新注册才能判断最后一项。

---

## 4. 目标查询—页面映射（冻结）

| 查询簇 | 承接页 | 本次状态 |
|---|---|---|
| PDF AI / chat with PDF / AI PDF reader | `/scenarios/pdf-qa`（中英新页） | B1 待建 |
| 多 PDF、论文比较、文献综述 | `/scenarios/paper-library`（重写） | B1 |
| NotebookLM / Gemini Notebook alternative、API / MCP | `/compare/notebooklm`（深化） | B1 |
| AI knowledge base chatbot、免登录资料问答 | `/scenarios/public-kb-qa`（重写） | B1 |
| MCP knowledge base / RAG API / local AI knowledge base | `/integrations/mcp`、`/help/api-access*`、`/scenarios/agent-kb` | 已存在，B1 仅小幅对齐 |
| 泛 personal AI knowledge base | `/`（首页） | 已存在；本次只改叙事，不另建同义页 |

没有关键词平台导出，不写月搜索量；Trends 只保留同组相对值。

---

## 5. 基线快照（修改前）

Release A 改动前的公开页状态，作为 B2 全量复测的对照：

| 检查项 | 值 | 来源 |
|---|---|---|
| sitemap URL 数 | 118 | `web_ui::docs::sitemap_xml()` |
| `/desktop` 状态码 | 200（SSR 空壳 + 客户端 `<Redirect>`） | 修复前 `app.rs` 路由表 |
| `/desktop/buy` | 404 | fallback |
| 品牌站主 CTA | `/login?next=/dashboard`，另有 `/desktop` 客户端入口 | `context-os-landing` Navbar |
| 品牌站文案 | "BYOK 计费"、"Agentic 知识工作台"、Windows 下载、竞品能力表 | 同上 Hero / Product / llms.txt |
| 注册事件归因字段 | 0 条 | 本地库聚合 |

---

## 6. Release A 验收记录（2026-11-06）

主仓库提交 `bf68d693`（Release A）+ `c2496424` / `51dae0a2`（浏览器用例对齐）；品牌站提交 `59fc413`。

| 门径 | 命令 | 结果 |
|---|---|---|
| 共享契约单测 | `cargo test --lib`（`contracts/`） | 14 passed（新增 4 条注册契约用例） |
| 后端注册用例 | `cargo test -p transport-http --lib auth_register` | 4 passed（含新增「注册事件带首触 metadata」） |
| web-ui 单测 | `cargo test -p web-ui --lib` | 29 passed（归因 8 条、页头镜像 2 条） |
| 类型检查 | `cargo check -p web-ui -p web-server`；`cargo check -p web-ui --target wasm32-unknown-unknown --features hydrate` | passed |
| Leptos 构建 | `cargo leptos build`（debug，供浏览器用例） | ok |
| 浏览器用例 | `auth-attribution` | 8 passed（首触 UTM 上送、无归因、恶意 next、next 互链、认证页语言切换、桌面 301、`/desktop/buy` 404） |
| 浏览器用例 | `b12-polish` + `home-journey` + `en-journey` | 15 passed（先修正两处 2026-10-15 首页改版后过期的断言，见 `c2496424`） |
| 浏览器用例 | `public-help-journey` + `page-family-layout` | 22 passed（页头语言逻辑变更无布局回归） |
| 品牌站构建 | `npm run build` | ok（Next 静态导出 6 页） |

**执行环境说明**：本机 Playwright 1.53 缺少对应 chromium 构建，改用系统 Chrome（`channel: chrome`）跑同一份用例，未改仓库配置。

**未执行（需单独批准）**：`bash scripts/test-l1.sh` 全量 L1；真实 LLM 激活验收；线上部署与线上遍历 sitemap。

**发现但未处理（与本次改动无关）**：`contracts/tests/module_fixtures.rs::workspace_list_minimal_fixture_roundtrips` 因 fixture 缺 `last_active_at`（DTO 已含该字段）而失败，属既有漂移。

---

## 7. 生产发布与线上验收（2026-11-06）

**发布**：`deploy-backend.sh` → rev `144bb9fa`；`deploy-frontend.sh` → rev `144bb9fa`；`deploy-public-sites.sh landing` 同步。发布脚本自检通过（`api_health:200`、`pub_desktop:301`、`pub_en_desktop:301`、`pub_login:200`）。

| 线上检查 | 结果 |
|---|---|
| `GET /desktop` | `301 → https://app.contextlm.top/` |
| `GET /en/desktop` | `301 → https://app.contextlm.top/en` |
| `GET /desktop/buy` | `404` |
| 品牌站中英文首页 | `desktop` / `BYOK` / `Windows` 命中 0；全部主 CTA → `/register?next=%2Fchat` 且带 utm；旧 `login?next=` CTA 命中 0 |
| `sitemap.xml` | 118 条 URL，`/desktop` 0 条 |
| `llms.txt` | 仅剩「Claude Desktop」客户端集成（合法引用），无退役入口与 BYOK |
| 认证页 | `/login`、`/register` 均输出 `noindex, follow` |
| 认证页语言切换 | 真实浏览器点 EN：URL 保持 `/login`，标题与正文切英文，未请求 `/en/login` |
| 浏览器注册 | 品牌站 hero CTA → `/register?next=%2Fchat&utm_source=portal&utm_medium=hero&utm_campaign=signup…` → 勾选同意 → 落入 `/chat`（Release A 之前该表单必然失败） |
| 首触归因 | 生产 `registered_with_utm_30d` 由 0 增至 2（API 与浏览器各一次） |
| 首个带引用回答 | 专用项目上传 `release-a-acceptance.md` → `completed` → RAG 提问返回 `ORBIT-7731` / 14 天，`event: citations` 一条 `citation_id=1`，`doc_id` 匹配 |
| 汇总任务 | 生产 `ANALYTICS_ROLLUP_ENABLED=true`，`daily_product_metrics` 已有 64 行——无需改配置 |

**验收账号（需长期标记为测试，不计入真人转化）**：`acceptance-release-a@contextlm.top`（API 流程，项目「Release A Acceptance」）、`acceptance-ui-release-a@contextlm.top`（浏览器流程）。

**已知观察（未处理，不属 Release A）**：Cloudflare 对 `/pkg/*.wasm` 返回 `cf-cache-status: DYNAMIC`，每次访问都回源拉约 3 MB；本次验收期间弱网下曾在 23 秒水合完成，也出现过一次 `ERR_CONNECTION_CLOSED`。属缓存/构建优化候选，留给 B2 评估。

---

## 8. Release B2 技术修整与全量复测（2026-11-07）

线上发现并修复 6 类问题，发布 rev `291b94b4`：

| 问题 | 修复 |
|---|---|
| 组件型双语页（`/integrations`、`/compare`、`/scenarios`、`/help/release-notes`）进了 sitemap 却没有 `hreflang="en"` 回链 | 新增 `docs::has_en_surface()`，sitemap 与 DocSeo 共用同一判断，并加测试防止再次分叉 |
| 中文首页不声明英文镜像 | 首页固定输出 zh-CN / en / x-default 三向 |
| `/en/pricing` 标题是中文 | Title 改为按页面显式 locale 输出；移除子页重复 Title |
| 定价页无 meta description | 新增 `pricing.seoDescription`（中英），由 PricingPage 统一输出 |
| 第三方声明页两个 H1 | 正文剥掉文档级 `#` 标题，只留 LegalShell 的 H1 |
| 分享页参与索引 | 公开知识库与分享者主页改为 `noindex, follow` |

**全量复测**：`scripts/check_public_seo.py` 扫 sitemap 全部 **120** 个 URL，逐条校验状态码、canonical、robots、description、单一 H1、双向 hreflang——**0 问题**。

**仍未做**：Agent API 双语 canonical（等 GSC 实际报表示例）；B1 的两套真实演示项目与「演示—页面」一致性门径。
