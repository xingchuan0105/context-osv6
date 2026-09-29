# 生产 Next 前端基准巡检（Live Recon）

**日期**: 2026-09-28
**状态**: 事实基线（Baseline Evidence）
**证据来源**: `https://app.contextlm.top` 线上实站 Playwright 巡检（E2E 云账号登录态 + 匿名态截图/DOM，素材存档 `/tmp/prod-recon/out/`）

## 0. 基准源裁决

| 候选源 | 结论 |
|--------|------|
| `context-os-pi/frontend_next` 本地副本 | **已落后**（用户裁决），只作历史参考 |
| `github.com/xingchuan0105/context-os` | **旧代际**（notebooks/sources/podcasts 时代，最后提交 2026-02-24），不代表现行产品 |
| `app.contextlm.top` 线上渲染产物 | **唯一权威基准** |

> 注意：VPS 上部署的 Next 源码不在本仓（context-osv6 只有 `frontend_rust` 与 `archive/frontend-freeze-*`）。本文档从线上渲染结果反推结构，像素级证据见巡检存档。

## 1. 生产路由清单（实测可达性）

| 路由 | 匿名 | 登录态 | 说明 |
|------|------|--------|------|
| `/` | → `/login` | → `/chat` | 无公开首页，根即登录门 |
| `/login` `/register` `/reset-password*` | ✓ | | 居中卡片式认证页 |
| `/chat` | 门控 | ✓ | 应用壳：顶栏 + 左栏 + 画布 |
| `/dashboard` | 门控 | ✓ | 工作区列表页（全部/我的工作区/我的收藏 + 网格视图） |
| `/settings` `/settings/usage` | 门控 | ✓ | 左导航 + 右内容两栏设置页 |
| `/pricing` | ✓ | ✓ | 营销页头 + 三档会员卡 + 支付渠道切换 |
| `/help` `/help/faq` `/help/api-access*` | 门控 | ✓ | 帮助中心（`/faq` 裸路径 404） |
| `/integrations` `/integrations/mcp` `/integrations/cursor` `/integrations/claude-desktop` | ✓ | ✓ | MCP 承接页 |
| `/shared/kb/:token` `/shared/u/:uid` | ✓ | | 公开分享页（无私有 chrome） |
| `/docs` `/billing` `/faq`（裸） | 404 | 404 | **不存在，勿作为路由目标** |

## 2. 壳层结构（实测）

### 2.1 应用顶栏（`/chat`、`/dashboard`、`/settings`、`/help` 统一）
- 左：黑色圆角 logo 块 + `Context-OS` wordmark
- 右：`分享▾`（下拉）· `上手` · 通知铃（红点角标）· `账户`
- 底边 1px hairline，无阴影

### 2.2 左栏 rail（`/chat`）
- 顶部：`+ 新对话` pill 按钮（白底 hairline 边框）
- 分区：`最近`（会话列表，空态「还没有最近对话」）→ `工作区` + 右上「查看全部工作区」
- 画布顶部次级 pills：`本对话` · `添加文件`
- 主区居中 hero：标题「有什么想问的？」+ 副文案 + 「当前：聊天」范围行 + composer（`输入问题...` + `网络搜索` chip + 范围说明 + 圆形发送钮）

### 2.3 Dashboard（工作区总览）
- 次级筛选 pills：全部 / 我的工作区 / 我的收藏
- 右上：客户端 · 搜索图标 · 网格/列表切换 · 排序下拉 · `+ 新建工作区` pill
- 卡片网格：虚线「新建工作区」占位卡 + 工作区卡（图标/名称/来源数/日期/所有者）
- 页脚：`品牌官网 · 工作台 · 产品帮助 · 定价 · 客户端 · 法律中心 · 用户协议 · 隐私政策 · 开源声明` + `© 2026 Context-OS`
- 右下角悬浮「邀请有礼 ¥5」胶囊

### 2.4 Settings（设置）
- 面包屑：`返回工作台 | 设置`
- 左栏：`搜索设置...` 搜索框 + 分组导航（个人资料 / **自定义 Provider** / 用量信息 / 偏好 / 安全）
- 右栏：分区卡片；个人资料页有渐变封面 + 头像 + `编辑资料` pill
- ⚠️ 「自定义 Provider」是云端 BYOK 入口 —— 新版本须移除（见融合文档 D-BYOK）

### 2.5 用量页（`/settings/usage` 消费明细）
- 标题行 + 右侧黑色 `升级 Plus` pill
- 当前方案行：`FREE → 升级 Plus/Pro`（橙色链接）
- 两张配额卡（近 5 小时 / 近 7 天）：`0 / 无限制 tokens` + 细进度条 + `预计 0m 后缓解`
- 注释行提及自定义 Provider —— 随 BYOK 移除一并改写
- 「近 7 日消费趋势」空态 + 绿色提示横幅「按当前用量，本月无需升级」

### 2.6 定价页（`/pricing`）
- 营销顶栏（与 app 顶栏不同）：logo + `定价/客户端/法律中心/中文 EN` + 黑色 `进入应用` pill
- 居中 hero「选择适合你的方案」+ 免责声明 + 月付/年付 pill + 支付方式 pill（`支付宝·人民币扫码 [推荐]` / `Creem 美元·国际卡`）
- 三档卡：Free ¥0 / **Plus ¥49（橙色描边 +「推荐」角标 + 橙色 CTA）** / Pro ¥129；卖点 = 可分享工作区名额（3/10/100）

### 2.7 帮助中心（`/help`）
- 保留应用顶栏 + `返回 Dashboard` 回链
- 编号分区卡片：1.账户与认证 2.工作区与会话 [Write 模式] 3.资料管理与 Doc Scope 4.分享与协作
- 右上 `账户设置` 快捷 pill

### 2.8 集成承接（`/integrations`）
- 面包屑 `集成承接` + h1「把 Context OS 知识库接进你的 AI 工具」+ 作者/更新日期行
- 快捷 pills：Agent API 文档 / 免费客户端 / 定价
- 大卡列表：MCP 接入总入口 / Cursor / Claude Desktop
- 正文强调「接入协议的单一事实源是 Agent API 文档」

### 2.9 认证页
- 奶油底 + 居中白卡：logo 块 + `品牌官网` 链接 + `欢迎回来` h1 + 邮箱/密码 + `忘记密码` 右链 + 黑色 `继续登录` 宽 pill + `去注册` 橙链 + `客户端` 链

## 3. 视觉语言（对照 STYLE_BASELINE 校准）

| 维度 | 实测 | 与规范关系 |
|------|------|-----------|
| 底色 | 暖米白 cream（约 hsl(60 23% 97%)） | 符合 Cream × Void |
| 主按钮 | 黑色实心 pill | 符合 |
| 强调色 | 橙（链接/推荐档/邀请浮标） | 符合品牌扩展决议 |
| 卡片 | 白底 + hairline 边框 + 8px 圆角 | 符合 |
| 次级操作 | 灰底 pill（分享/账户/筛选 chip） | 符合 |
| 字重 | 全文 400，层级靠字号+灰阶 | 符合「字重 400 走全场」 |
| 阴影 | 无 drop shadow | 符合 hairline-only |

## 4. 巡检未覆盖（需要时再补采）

- 工作区内部页（`/chat/p/:wid` 画布 + 右侧面板）——E2E 账号工作区为空，未采到内容态
- 分享管理页 `/dashboard/:wid/share` 完整区块（上一线程已对照 `context-os-pi` 副本 + 本轮已实现单页分享中心）
- 支付收银台（支付宝扫码弹层 / Creem 跳转）
- 移动端视口
