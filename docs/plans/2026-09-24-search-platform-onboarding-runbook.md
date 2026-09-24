# 站群搜索平台接入与 AI 引用观测手册（2026-09-24）

**状态**: 操作手册 + 记录表（人工在各平台控制台完成；本仓库不代替账号登录）
**范围**: `contextlm.top` 站群七个公开主机：apex、app、blog、sparklist、whyimright、elo、canju
**前置**: 2026-09-24 已部署 SEO 修复（http apex/www → https apex、各站 canonical/OG/sitemap、实体 `@id`），见 `git log` `fbd311949`
**上游**: [GSC 清单](./2026-08-12-gsc-onboarding-checklist.md) · [百度清单](./2026-08-12-baidu-ziyuan-checklist.md) · [测量 runbook](./geo-seo-measurement-runbook.md)

**非目标**: 排名或引用率承诺；把 verification token、账号信息写进 git。

执行顺序：① GSC → ② Bing（依赖 ① 导入）→ ③ 百度 → ④ AI 引用观测。①②③ 互不阻塞 ④。

---

## 1. Google Search Console：网域资源 + 全站 sitemap

### 1.1 为什么要网域资源

2026-08-12 的接入只覆盖 apex 与 app。网域资源（`sc-domain:contextlm.top`）一次验证覆盖所有子域，报表里可以同时看到 blog、elo 等卫星站的收录，也能在同一资源里提交所有子域的 sitemap。

### 1.2 添加与验证

1. 打开 https://search.google.com/search-console → 左上资源下拉 → **添加资源**。
2. 若列表里已有 `contextlm.top`（网域图标，无 `https://`），说明已是网域资源，跳到 1.3。
3. 选左侧 **网域**，输入 `contextlm.top`（不带协议和路径）→ 继续。
4. 复制 Google 给出的 TXT 值（`google-site-verification=…`）。
5. Cloudflare → `contextlm.top` → **DNS → Records → Add record**：Type `TXT`，Name `@`，Content 粘贴整段值，TTL Auto → Save。已有旧的 `google-site-verification` 记录时保留，不要覆盖。
6. 本机自检（出现该字符串即生效，通常 1–30 分钟）：

   ```bash
   dig TXT contextlm.top @1.1.1.1 +short | grep google-site-verification
   ```

7. 回 GSC 点 **验证**。旧的网址前缀资源（`https://contextlm.top/`、`https://app.contextlm.top/`）保留，不影响网域资源。

### 1.3 提交 sitemap（全部在网域资源内）

左侧 **索引编制 → 站点地图** → 「添加新的站点地图」框里逐条粘贴完整 URL → 提交：

| # | Sitemap | 形态 | 预期「已发现的网址」 |
|---|---|---|---|
| 1 | `https://contextlm.top/sitemap.xml` | urlset（含 hreflang） | 2（`/`、`/en`） |
| 2 | `https://app.contextlm.top/sitemap.xml` | urlset | 30（随发版变化） |
| 3 | `https://blog.contextlm.top/sitemap.xml` | Ghost 索引文件 | 子图自动展开（posts ≈43） |
| 4 | `https://sparklist.contextlm.top/sitemap.xml` | urlset | 15 |
| 5 | `https://elo.contextlm.top/sitemap.xml` | urlset | 6（不含 `/app`） |
| 6 | `https://whyimright.contextlm.top/sitemap.xml` | urlset | 1 |
| 7 | `https://canju.contextlm.top/sitemap.xml` | urlset | 1 |

状态为「成功」即可；「无法获取」时先在浏览器确认该 URL 返回 200 的 XML，再点该行重新提交。

### 1.4 网址检查（每条执行「测试实际网址」→「请求编入索引」）

优先检查本轮修复涉及的页面，不要批量狂点（每日配额有限）：

1. `https://contextlm.top/` — 确认 Google 选择的 canonical 为 apex
2. `https://contextlm.top/en` — 新增英文页
3. `https://blog.contextlm.top/` — 确认 `lang`、作者与发布者已更新
4. `https://elo.contextlm.top/help/elo` — canonical 已从首页改为自指
5. `https://app.contextlm.top/en` — `lang="en"`
6. `http://contextlm.top/` — 「网址检查」应显示「网页会自动重定向」，目标为 `https://contextlm.top/`

每条看三项：可抓取；用户声明的 canonical 与 Google 选择的一致；抓取到的 HTML 含正文 H1。

### 1.5 之后看什么

- 1–3 天：站点地图状态「成功」。
- 2–4 周：**网页 → 编入索引** 里 `blog.` / `elo.` 页面出现；「重复网页，Google 选择的规范网页与用户指定的不同」应逐步清零（旧的 http apex → blog 合并需重新抓取）。
- 4 周后：按 `geo-seo-briefs/gsc-directory-baseline-template.md` 填首份目录分组基线。

---

## 2. Bing Webmaster：从 GSC 导入

1. 打开 https://www.bing.com/webmasters ，用与 GSC 相同的 Google 账号登录（或 Microsoft 账号后再关联 Google）。
2. **My Sites / 我的站点** → **Import**（从 Google Search Console 导入）→ Continue → Google 授权页点 **允许**（只读：站点列表与 sitemap，不导入分析数据）。
3. 勾选 `contextlm.top`（网域资源）及列出的其它属性 → **Import**。导入的站点自动完成验证；已提交到 GSC 的 sitemap 一并导入，之后 Bing 定期同步 GSC 新增的 sitemap。
4. 进入站点 → **Sitemaps**：核对 1.3 的七条是否都在；缺哪条就点 **Submit sitemap** 手动补。
5. **URL Inspection**：对 `https://contextlm.top/` 与 `https://blog.contextlm.top/` 各检查一次。
6. 首批数据约 48 小时后生成。

### 2.1 API 方式（2026-09-24 已执行）

账号内已验证站点只有 `https://contextlm.top/`；Bing 接受把各子域 sitemap 挂在该站点下（已实测 Success）。key 存于 `avrag-rs/.env` 的 `BING_WEBMASTER_API_KEY`，接口为 `https://ssl.bing.com/webmaster/api.svc/json/<Method>?apikey=…`：

```bash
cd /home/chuan/context-osv6/avrag-rs && set -a && source .env && set +a
B=https://ssl.bing.com/webmaster/api.svc/json
S=$(python3 -c "import urllib.parse;print(urllib.parse.quote('https://contextlm.top/',safe=''))")
curl -s "$B/GetUserSites?apikey=$BING_WEBMASTER_API_KEY"                     # 已验证站点
curl -s "$B/GetFeeds?siteUrl=$S&apikey=$BING_WEBMASTER_API_KEY"              # sitemap 状态与 URL 数
curl -s "$B/GetUrlSubmissionQuota?siteUrl=$S&apikey=$BING_WEBMASTER_API_KEY" # URL 提交配额
curl -s -X POST -H 'Content-Type: application/json' "$B/SubmitFeed?apikey=$BING_WEBMASTER_API_KEY" \
  -d '{"siteUrl":"https://contextlm.top/","feedUrl":"https://<host>/sitemap.xml"}'
curl -s -X POST -H 'Content-Type: application/json' "$B/SubmitUrlBatch?apikey=$BING_WEBMASTER_API_KEY" \
  -d '{"siteUrl":"https://contextlm.top/","urlList":["https://contextlm.top/"]}'
```

返回 `{"d":null}` 即受理；`ErrorCode 14 AuthorizationFailed` 表示 URL 不归属该站点。

执行记录（2026-09-24）：

| Sitemap | 状态 | URL 数 |
|---|---|---|
| `https://contextlm.top/sitemap.xml` | Success | 2 |
| `https://app.contextlm.top/sitemap.xml` | Success | 30 |
| `https://elo.contextlm.top/sitemap.xml` | Success | 6 |
| `https://whyimright.contextlm.top/sitemap.xml` | Success | 1 |
| `https://canju.contextlm.top/sitemap.xml` | Success | 1 |
| `https://blog.contextlm.top/sitemap.xml` | Pending（排队处理） | — |
| `https://sparklist.contextlm.top/sitemap.xml` | Pending（排队处理） | — |

`SubmitUrlBatch` 已提交 5 条：`https://contextlm.top/`、`/en`、`https://blog.contextlm.top/`、`https://elo.contextlm.top/help/elo`、`https://app.contextlm.top/en`（配额 1000 → 995/日）。2–3 天后用 `GetFeeds` 复查两条 Pending。控制台第 1–4 步（从 GSC 导入）仍可执行，已提交的 sitemap 不会重复。

若导入列表里没有网域资源：点 **Add site** 手动添加 `https://contextlm.top`，验证方式选 **DNS TXT/CNAME**（Cloudflare 写入 Bing 给出的记录），再按第 4 步提交 sitemap。

---

## 3. 百度搜索资源平台：抓取诊断

### 3.1 前置：站点验证状态

打开 https://ziyuan.baidu.com/site/index ，确认 `https://contextlm.top` 显示已验证。未验证时：验证文件 `https://contextlm.top/baidu_verify_codeva-FzCesrSAvK.html` 已在线（200），在该站点的验证页选 **文件验证 → 完成验证** 即可。百度站点按协议区分；本站只以 `https://contextlm.top` 为站点，不要另加 http 站点。

### 3.2 抓取诊断（修复后的复核）

`http://contextlm.top/` 此前被跳到博客主机，现已 301 到 `https://contextlm.top/`。百度蜘蛛会跟随 301；复核在 https 站点内进行：

1. 站点管理 → 选 `https://contextlm.top` → 左侧 **数据统计 → 抓取诊断**（直达：https://ziyuan.baidu.com/crawltools ）。
2. 抓取类型选 **PC**，路径留空（即首页）→ **抓取**。再以 **移动** 类型各抓一次。
3. 输入 `en` 再抓一次（即 `https://contextlm.top/en`）。
4. 每条结果点开 **查看**，核对：
   - 抓取状态「成功」，HTTP 200；
   - 下载的 HTML 含 `<html lang="zh-CN">`（`/en` 为 `lang="en"`）、`<link rel="canonical" href="https://contextlm.top"…>` 与首页 H1；
   - IP 为当前服务器出口（Cloudflare 边缘 IP 亦正常）。
5. 若提示「抓取失败 / DNS 失败 / 连接超时」：该工具每站每周 70 次，隔 10 分钟重试一次；仍失败时到 **数据统计 → 抓取异常** 查看原因，常见为 Cloudflare 对百度蜘蛛挑战，需在 Cloudflare → Security → WAF 为 `Baiduspider` 放行。

6. 若提示 **「DNS无法解析IP」**（网站IP 显示「报错」、下载时长接近 0）：蜘蛛未发出请求，是百度侧解析缓存或解析节点失败。先用 DoH 复核解析（下方命令）；各家均正常时，在该抓取结果页点 **报错** 通知百度更新 IP，数小时至 1–2 天后重抓；超过 3 天仍失败，到 **反馈中心** 提交工单并附抓取详情截图。不要为此删除重建解析或更换 DNS 服务商。

   ```bash
   for ep in "https://dns.alidns.com/resolve" "https://doh.pub/resolve" "https://dns.google/resolve"; do
     curl -s -H 'accept: application/dns-json' "$ep?name=contextlm.top&type=A"; echo; done
   ```

#### 3.2.1 执行记录

| 时间 | 网址 | 结果 | 处理 |
|---|---|---|---|
| 2026-09-24 13:30 | `https://contextlm.top/`（PC） | 失败：DNS无法解析IP，网站IP 报错，下载 0.002 秒 | DoH 复核（AliDNS / DNSPod / Google / Cloudflare）均 NOERROR，A `104.21.90.45`、`172.67.194.242`，NS 为 Cloudflare，无 DS（非 DNSSEC 故障）→ 判定百度侧缓存；点「报错」，待重抓 |

### 3.3 sitemap 与手动提交

**资源提交 → 普通收录 → sitemap**：确认 `https://contextlm.top/sitemap.xml` 在列表中；不在则添加，选中后点 **更新所选** 让百度重新抓取新版本（本轮新增 `/en`）。sitemap 提交入口有权限门槛，未开通时以 API 推送 + robots.txt 的 `Sitemap:` 声明（已含 apex 与 app 两条）+ 手动提交覆盖，入口开通后补提交。**手动提交** 框贴：

```
https://contextlm.top/
https://contextlm.top/en
```

**API 推送（普通收录）**：`data.zz.baidu.com/urls` 接口的 `site` 参数与站点一一绑定，只接受该 host 下的 URL；子域返回 `not_same_site`，每个主机要在资源平台各自验证后才可推送。

```bash
set -a && source avrag-rs/.env && set +a
printf 'https://contextlm.top/\nhttps://contextlm.top/en\n' > /tmp/baidu-urls.txt
curl -H 'Content-Type:text/plain' --data-binary @/tmp/baidu-urls.txt \
  "http://data.zz.baidu.com/urls?site=https://contextlm.top&token=$BAIDU_PUSH_TOKEN"
```

#### 3.3.1 执行记录

| 时间 | 操作 | 结果 |
|---|---|---|
| 2026-09-24 | API 推送 `/`、`/en` | `success:2`，当日剩余配额 `remain:8`（配额约 10/日） |
| 2026-09-24 | API 推送 `app.`、`blog.` URL | `not_same_site` 拒绝，未消耗配额；子域需各自验证站点 |

`app.contextlm.top` 若已验证，同样在其站点内对首页做一次抓取诊断。blog 等卫星站如需覆盖百度，需各自添加站点并验证；Ghost 的 sitemap 是索引文件，百度对索引文件支持差，提交子图 `https://blog.contextlm.top/sitemap-posts.xml`。

---

## 4. AI 引用观测（D2，ChatGPT / Perplexity × 固定三问）

### 4.1 固定口径

| query_id | 意图 | 问题（原样粘贴，不改字） |
|---|---|---|
| q1 | brand | Context OS 是什么？ |
| q2 | category | 个人 AI 知识库怎么选？ |
| q3 | compare | Context OS 和 Notion AI 有什么区别？ |

- 平台：ChatGPT（engine `openai`）、Perplexity（engine `perplexity`）。共 6 条记录。
- 会话：浏览器 **无痕窗口**，不登录；ChatGPT 若强制登录，用无个性化记忆的账号并在记录里把 `session_policy` 写为 `authenticated-approved-session`。
- 每个问题开 **新会话**，只问一次，不追问、不重新生成。
- 英文面另有 `observation-bundle-2026-09-en.json`（What is Context OS? 等三问），流程相同，可同日一并录制。

### 4.2 录制步骤（每条）

1. 打开 https://chatgpt.com （或 https://www.perplexity.ai ）无痕窗口，新会话。
2. 粘贴问题 → 等回答完整生成。
3. 记下模型名：ChatGPT 看界面模型选择器（未登录显示的默认模型名）；Perplexity 看回答顶部或设置中的模型（默认记 `perplexity-default`）。
4. 复制回答全文（ChatGPT 回答下方复制按钮；Perplexity 回答下方 Copy）。
5. 按出现顺序记下每条引用来源的完整 URL：ChatGPT 为回答内来源角标 / 底部「来源」；Perplexity 为顶部 Sources 卡片。
6. 按 4.3 格式追加到 `docs/plans/geo-seo-briefs/observation-bundle-2026-09.json` 的 `observations` 数组。

### 4.3 单条记录格式

```json
{
  "observation_id": "2026-09-openai-q1",
  "engine": "openai",
  "model": "<界面显示的模型名>",
  "query_id": "q1",
  "query_text": "Context OS 是什么？",
  "answer_text": "<回答全文>",
  "citations": [
    { "uri": "https://example.com/source-1", "position": 1 }
  ],
  "observed_at": "2026-09-25T10:00:00+08:00",
  "locale": "zh-CN",
  "session_policy": "anonymous-clean-session",
  "panel_version": "panel-v1",
  "collection_method": "manual_export",
  "timepoint": "baseline",
  "repetition": 1
}
```

- `observation_id` 规则：`YYYY-MM-<engine>-<query_id>`。
- `citations` 无引用时写 `[]`；`position` 从 1 起按出现顺序编号。
- `answer_text` 中的换行保留为 `\n`；双引号转义为 `\"`（直接粘到编辑器的 JSON 字符串里通常会自动处理）。
- 不记录账号、邮箱或会话链接。

### 4.4 生成测量报告

6 条录完后：

```bash
cd /home/chuan/GEOHub
.venv/bin/geo-seo-hub measure \
  --input /home/chuan/context-osv6/docs/plans/geo-seo-briefs/observation-bundle-2026-09.json \
  --output runs/contextlm-measure-2026-09
```

命令输出 `"status": "completed"` 与 `warning_count` 即成功；报告在 `runs/contextlm-measure-2026-09/<run-id>/visibility-report.json`（另有 `quality-report.json`）。JSON 字段有误时命令会报出具体字段，按提示修正后重跑。

### 4.5 判读（不设 KPI，只记趋势）

- 是否提到品牌：回答里出现 Context OS / ContextLM 且指本产品（不是同名的 SJTU ContextLM 论文或 FUTO 输入法模型）。
- 是否引用本站：`citations` 含 `*.contextlm.top`。
- 连续两个月 q1 未提及本产品 → 回看 `https://app.contextlm.top/` 与 `/help/faq` 的回答就绪度（`geo-seo-hub diagnose`）。

---

## 5. 记录表（完成后回填，不写 token）

| 日期 | 项 | 结果 | 备注 |
|---|---|---|---|
| 2026-09-24 | GSC 网域资源 `sc-domain:contextlm.top` 验证 | ☑ 成功 | 按用户反馈 |
| 2026-09-24 | GSC sitemap 1–7 提交 | ☑ 7/7 成功 | 按用户反馈 |
| 2026-09-24 | GSC 网址检查 1–6 | ☑ 完成 | 按用户反馈 |
| — | Bing 从 GSC 导入 | — 不需要 | 已走 API 完成 sitemap 与 URL 提交，站点已验证 |
| 2026-09-24 | Bing sitemap 提交（API） | ☑ 7/7 Success | 复查全部成功；blog UrlCount 4 为索引文件内子 sitemap 数 |
| 2026-09-24 | Bing URL 提交（API） | ☑ 5 条 | 配额余 995/日 |
| 2026-09-24 | 百度 `https://contextlm.top` 验证 | ☑ 已验证 | 抓取诊断与推送准入密钥均可用，反推已验证 |
| 2026-09-24 | 百度抓取诊断 首页 PC / 移动 / `/en` | ☐ 成功 | 首次 PC：DNS无法解析IP（百度侧），已报错待重抓，见 §3.2.1 |
| 2026-09-24 | 百度 sitemap 更新 + 手动提交 | ☐ 完成 | API 推送 apex 2 条成功（§3.3.1）；sitemap 入口未开通（权限门槛），由 robots.txt `Sitemap:` 声明兜底；手动提交框待控制台操作 |
|  | AI 观测 zh 6 条 | ☐ 录完 | measure run_id： |
|  | AI 观测 en 6 条（可选） | ☐ 录完 | measure run_id： |
|  | 品牌提及 / 引用本站 | openai q1–q3：　perplexity q1–q3： |  |

下次复查：GSC 编入索引与重复网页报告在 2026-10 中旬；AI 观测每月一次，沿用同一 `panel-v1` 三问。
