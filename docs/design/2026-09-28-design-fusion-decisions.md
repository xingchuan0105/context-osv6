# 设计融合裁决（Fusion Decisions）

**日期**: 2026-09-28
**状态**: 五项裁决已确认（§5），对应实现已落地（§7）
**输入**: [生产基准巡检](./2026-09-28-prod-next-baseline-recon.md) · [Rust 现状盘点](./2026-09-28-rust-frontend-audit.md) · Grok 参考截图 12 张（E:\OneDrive\桌面\ + C:\Users\xingc\Pictures\Screenshots）
**体系底座**: [STYLE_BASELINE.md](./STYLE_BASELINE.md)（Cream × Void 不动）

## 0. 总原则

> 功能不同的部分学**设计语言与信息架构**，不抄功能本身。
> 我们与 Grok 的错位功能：**MCP**（本地 RAG 接入，对外承接）与**分享**（创作者对外问答基础设施）。这两块的入口、说明页、设置页、管理页按 Grok 式语言设计。

## 1. 权威矩阵（哪个实现说了算）

| 面 | 权威源 | 规则 |
|----|--------|------|
| Chat / Workspace 逻辑与交互 | **Rust 前端** | 会话模型、项目 rail、右侧面板、composer、附件语义、笔记弹窗 —— 以现有 Rust 实现为事实源，Grok 仅提供视觉修饰 |
| 帮助中心 / 说明文档 | **生产 Next** | 信息架构、分区组织、承接页模式以生产版为丰满实现移植到 Rust |
| 充值 / 定价 / 套餐 | **生产 Next** + Grok 视觉 | 三档卡 + 支付宝/Creem 双通道维持生产结构；付费弹窗/收银台视觉学 Grok（见 §3-B） |
| 云端 BYOK | **删除**（新版本需求） | D-BYOK |
| Admin 管理后台 | **完全隔离** | D-ADMIN |
| 营销/法务/公开页 | 生产 Next 结构 | Rust 已实现者保持，缺的补齐 |
| MCP | **提升为与文档同级的独立入口** | D-MCP |

## 2. Grok 设计要素提取（按截图）

### A. 聊天壳（ScreenShot_233552）
| 要素 | 细节 | 采纳 |
|------|------|------|
| 左下角账户菜单 | 菜单项：邮箱头 / 设置 / 帮助▸（flyout：反馈、常见问题、发行说明、社区、已共享的链接）/ 升级套餐 / 退出登陆；红底圆形头像 | ✅ 账户菜单补「帮助▸」flyout 全套入口 |
| 字号阶梯 | 欢迎语为大号字距宽松标题；rail 行小号灰 | ✅ hero 放大、增加字距 |
| 欢迎语 | 居中大标题「我们应该探索什么？」+ 圆角 composer（placeholder `输入 @ 以搜索您的应用`） | ✅ 文案本地化为知识库语境 |
| rail 视觉 | rail 与会话区有**底色分界**（rail 略深/异色），顶部图标行（logo/搜索/收起），分区标题灰色小字，底部账户行 | ✅ rail 独立底色 + 分界 hairline |
| composer 工具行 | `+` 附件 / `Fast` 模式下拉 / mic / 语音模式 icon，全部圆形钮 | ✅ 已有，保持 |
| 私密模式开关 | 顶栏右侧 toggle | ⏸️ 暂无该功能，不抄 |
| 促销卡片 | hero 下方可关闭的 upsell 卡 | ⏸️ 无此业务，不抄 |

### B. 付费页（233838 / 233924）
| 要素 | 细节 | 采纳 |
|------|------|------|
| 套餐弹窗 | 居中卡片 + logo + 标题 + 个人/商业分段开关 + 档位卡网格（推荐档蓝/橙描边 + 角标 + 黑 CTA） | ✅ 形态采用，**去掉「商业」分段**（我们不做企业版），档位沿用生产三档 |
| 收银台 | 左侧深色摘要面板（logo/金额/周期/订单小计）+ 右侧白色表单面板（联系信息/支付方式/条款/订阅钮） | ✅ 结构采用，支付方式 = 支付宝扫码 + Creem |
| 货币切换 | CNY/USD 小 toggle | ⏸️ 按渠道决定币种即可，不做手动切换 |

### C. 反馈功能（234011 / 234047）
| 要素 | 细节 | 采纳 |
|------|------|------|
| 反馈弹窗 | 居中卡：标题+X / 原因下拉 / 大 textarea / 附件拖放区（0/5 上限）/ 发送钮 | ✅ 新增反馈入口（挂「帮助▸」菜单 + 设置） |
| 原因分类 | 举报类选项（Grok 特有）+ 反馈类（一般意见/报告错误） | ✅ 我们只要反馈类两项 |
| 剪贴板 toast | 深色小胶囊 + ✓ +「已添加到剪贴板」 | ✅ 已有一致 toast 通道 |

### D. 发行说明（234126）
| 要素 | 细节 | 采纳 |
|------|------|------|
| 页面形态 | **保留 chat 左 rail**，主区居中栏：h1 + 分隔线 + 条目两栏（左日期/右分组内容含子分组项目符号） | ✅ 新增 `/release-notes`（或 `/help/releases`），进入「帮助▸」flyout |
| 仓库纪律 | 每次发版须追加条目 | ✅ 写入 AGENTS.md：发版必更新发行说明页 |

### E. 文档站（234156）
| 要素 | 细节 | 采纳 |
|------|------|------|
| 顶栏 | logo + 一级链接（API/产品）+ 主题切换 + `Search Ctrl+K` + 黑色 CTA | ✅ 帮助/文档页顶栏加搜索入口 |
| 左导航 | 分组章节（Get Started/Connectors/…） | ✅ 帮助中心升级为分组左导航 |
| 正文工具 | `Copy for LLM` / `View as Markdown` / 版本 pill | ⏸️ 已有 llms.txt 协议，页面级按钮缓议 |
| 右侧 TOC | On this page | ✅ 长文档页加 TOC |
| **MCP 入口** | — | ✅ 用户裁决：MCP 是与文档**同级的顶层入口**，不单藏在 integrations 里 |

### F. 设置（234349 / 234446 / 234505）
| 要素 | 细节 | 采纳 |
|------|------|------|
| 形态 | **弹窗**（modal），非整页 | ⚠️ 决策点：Rust 当前是整页 `/settings`。Grok 形态更轻，但我们的设置含资料/用量/安全等重内容 → **建议保留整页**，吸收其分区导航与行式控件 |
| 左导航分组 | 概况（账户/外观/行为/通知）/ Grok（自定义）/ 数据与信息（数据管理） | ✅ 设置左导航按此分组重组 |
| 行式控件 | 每行 = 标题 + 说明 + 右侧控件（toggle/dropdown/按钮） | ✅ 替换现有表单堆叠 |
| toggle | 蓝色 accent | ⚠️ 用 `--cos-accent`（橙）——Grok 蓝不进我们的色轴 |
| 底部促销条 | 黑色 SuperGrok banner +「开通」钮 | ✅ 升级为「升级 Plus」横幅（Free 用户可见） |

### G. 数据管理（C:\Screenshots 三张）
| 要素 | 细节 | 采纳 |
|------|------|------|
| 分区 | 「数据与信息 > 数据管理」独立分区 | ✅ 设置新增数据管理分区 |
| 隐私开关行 | 模型优化/个性化/链接共享 toggles（各带说明段） | ✅ 按我们实际后端能力裁剪：只放真实存在的开关 |
| 资源管理行 | 查看文件与资源/共享链接/已删除对话/Cookie/清缓存/导出 → 右侧「管理/清除/导出」钮 | ✅ 映射到我们的：资料管理 / 已分享链接 / 清除本地缓存 / 导出数据 |
| 危险区 | 底部红字删除行（删除所有对话/删除账户），红色文字钮 | ✅ 危险操作统一红色区 + 确认流 |

## 3. 裁决条目（D-*）

### D-RAIL 左栏视觉
- rail 获得独立底色（`--cos-bg-secondary` 级，与会话区形成明暗分界）+ 右缘 hairline
- 顶部图标行：logo / 搜索 / 收起；底账户行：头像 + 菜单（含帮助▸ flyout）
- 「新对话」pill 置顶；分区标题灰色小字
- 来源：Grok-A + 现有两段式结构（Rust 权威）

### D-MENU 账户菜单补全
现有：主题/语言/登出 → 补齐：邮箱头、设置、帮助▸（反馈 / 常见问题 / 发行说明 / 已共享的链接）、升级套餐、退出登录

### D-ADMIN 管理后台隔离 ⭐
- `/admin/*` 从产品内**零入口、零链接、零菜单项**——无论用户是否 admin
- **现状违规点**：`account_menu.rs` 的 `account-admin-link` 对 admin 探测可见（`probe_admin_access`）→ 移除整段（信号、探测 Effect、菜单项、i18n 键）
- 管理员通过**同域深链** `/admin` 直达（已定：不做独立子域），产品内任何页面不暴露入口
- 账户菜单/设置/help 中任何 admin 痕迹全部移除

### D-BYOK 取消云端 BYOK ⭐
- 生产版设置有「自定义 Provider」入口；**Rust 版导航已不含此项**（tabs 仅 profile/preferences/billing/security）——保留现状不回退
- 用量页/帮助文中凡提「自定义 Provider/自带密钥」的文案一律改写为「经自有 Agent（MCP）接入」
- J2 表述与 PRODUCT_IA 一致：平台不托管用户密钥
- **已定（2026-09-28）：后端 BYOK API 同步下线**——前端摘入口 + `avrag-rs` 内 BYOK/provider-keys 端点、存储、服务一并移除

### D-MCP 顶层入口
- MCP 承接页提升为与「帮助/文档」同级的独立导航入口（公开页顶栏 + 产品内帮助区）
- `/integrations/mcp` 保持 canonical，但入口不再只藏 integrations 列表

### D-REL 发行说明
- 新增产品内发行说明页（Grok 双栏：左日期/右分组条目），挂在「帮助▸」
- 仓库纪律：发版必须同步更新（写入 AGENTS.md 工作协议）

### D-FB 反馈功能
- 新增反馈弹窗：原因下拉（一般意见/报告错误）+ 描述 + 附件（≤5，拖放区）+ 发送
- 入口：账户菜单 ▸ 帮助 ▸ 反馈
- **已定（2026-09-28）：开发后端收件接口**——`POST /api/feedback`（avrag-rs 持久化 + 管理端可见）

### D-DATA 数据管理分区
- 设置新增「数据管理」：资料管理入口 / 已分享链接管理 / 清除本地缓存 / 导出账户数据 / 危险区（删除全部对话、删除账户）
- 只呈现后端真实能力——无导出接口则该项不显示（待查 backend：export/delete-account 能力）

### D-SETTINGS 设置形态
- **已定（2026-09-28）：Grok 式 modal**——设置改为模态层：左侧分组导航（账户/个性化/通知/数据管理/安全），右侧行式控件（标题+说明+右控件），Esc/遮罩关闭
- `/settings` 路由保留为 canonical 地址，打开即呈现 modal 形态；深链 `?tab=` 映射到左导航选中项

### D-HERO 欢迎区
- hero 标题放大、字距放宽、上下留白加大；composer 保持 pill 工具行
- 范围行「当前：聊天/项目」保留（我们的差异化语义）

### D-PRICING 付费
- 沿用生产三档卡（Free/Plus/Pro + 推荐描边 + 橙 CTA + 支付渠道 pill）
- 借鉴 Grok 收银台左右分栏（深色摘要 + 白表单）
- 无企业版、无年付折扣复杂度（保持现有）

## 4. 执行纪律（落到流程）

1. **入口审查**：每个可浏览页面必须能到达（导航/菜单/页脚任一）——review 时逐页核对
2. **Grok 式检查清单**：新页面或改版页对照清单——行式控件、分区导航、hairline、pill 主钮、400 字重、无阴影
3. **发版必更新发行说明页**
4. **后端能力前置**：UI 只呈现真实端点（本轮已删 sources/paste）；缺接口的功能先标记待裁决
5. **像素基准**：visual-baseline spec 遍历全路由截图；融合完成后补一组「生产对照」基线

## 5. 已确认的裁决（2026-09-28 用户逐项指认）

| # | 问题 | 裁决 |
|---|------|------|
| Q1 | 设置页形态 | **Grok 式 modal**（D-SETTINGS 已改写） |
| Q2 | 反馈功能落点 | **开发后端收件接口**（D-FB 已改写） |
| Q3 | admin 隔离深度 | **同域深链**：`/admin` 保留直达，产品内零入口；不做独立子域 |
| Q4 | 「上手」入口 | **保留**为顶栏 onboarding 承接 |
| Q5 | BYOK 后端接口 | **同步下线**（D-BYOK 已改写） |

## 6. 源码级基准补充（2026-09-28）

GitHub `xingchuan0105/context-osv6` 的 `backup/pre-vps-upgrade-20260713` 分支含 `frontend_next/`（2026-07-13 快照）——**比 `context-os-pi` 副本（2026-05-06）和 GitHub `context-os`（2026-02-24 notebooks 代际）都新**，是最接近生产的可读源码：

- 路由组：`(app)/(auth)/(marketing)/(desktop)/(account)/admin/invite/shared`；`(app)/layout.tsx` 仅为 `ProtectedRouteGate`（**无会话 rail**——证实分享/设置等管理面独立裸页布局）
- 设置 tabs：profile/appearance/security/notifications/billing——**无 BYOK 入口**，与 D-BYOK 一致
- 组件粒度：`components/settings/*-panel`、`components/share/parts/*`（control-bar/invite/insights/activity）、`components/billing/PricingCards+PaywallModal+UsageMeter`、`components/workspace/*`（含 tiptap 笔记编辑器与左右 rail）
- **限制**：该快照无 `/chat` 路由（chat 壳为更晚形态），chat 区域以线上巡检与 Rust 现行实现为准；本地存档 `/tmp/ctxv6-backup/frontend_next`（临时克隆，不入库）

## 7. 落地状态（2026-09-29 实现批次）

| 决策 | 状态 | 落点 |
|------|------|------|
| D-ADMIN | ✅ | `account_menu.rs` 摘除 `probe_admin_access`/`account-admin-link`；`web-sdk` 删除 `probe_admin_access`；`/admin/*` 深链保留，spec 断言零产品入口 |
| D-BYOK | ✅ | 云端 BYOK 由迁移 `0096` 退役（无残余端点）；前端无 providers 分区，`?tab=providers` 回落 profile 有 spec 断言 |
| D-FB | ✅ | `POST /api/v1/feedback` + `GET /api/v1/admin/feedback`（迁移 0097 + `FeedbackRow` + memory/PG 适配 + `AdminContext` 校验）；前端反馈弹窗挂「帮助▸」flyout，`/admin/feedback` 收件页 |
| D-REL | ✅ | `/help/release-notes` 双栏页；「帮助▸」flyout 入口；AGENTS.md 已写入发版纪律 |
| D-MCP | ✅ | 公开顶栏 `mkt-nav-mcp`（`/integrations/mcp`）+ 帮助中心 MCP 卡片 |
| D-SETTINGS | ✅ | `/settings` 重写为 Grok 式模态层：左分组导航（资料/偏好/计费/数据管理/安全 + 用量），右行式控件；Esc 与遮罩回 `/chat`；`?tab=` 深链不变；左导航底部补帮助/法律链保持两跳可达 |
| D-HERO | ✅ | hero 标题 `clamp(28px,4vw,40px)`、留白加大（22vh）、hint 降次级；`.app-navigation` 加 `border-right` hairline 分界 |
| D-PRICING | ✅ | 三档卡（free/plus/pro），plus 推荐徽标 + 描边；CNY+USD 双价；滚动限额行（5h/7d + 乘数 M，移植生产 `planLimits` 表）；`checkout_available` 接入禁用态；SDK `BillingPlan` 补 `price_label_usd/checkout_available/quotas` |
| D-DATA | ✅ 部分 | 数据管理分区已建（本地缓存清除 + 分享入口）；后端无自助导出/销户接口 → 按纪律 #4 不渲染虚假按钮，附件与导出待后端接口再议 |

### 本轮连带修复的真缺陷
- `app-dialog-wide` 未 `open` 时 `display:flex` 覆盖 UA 样式 → 透明遮罩拦截全局点击；改为 `display` 仅挂 `[open]`
- SSR 端 locale 恒 zh（wasm 端才读 localStorage）→ `i18n.rs` 增 SSR `cookie_get`，从 `leptos_axum` 注入的 `http::request::Parts` 读 `avrag.ui.locale`，SSR 直出对应语言、水合一致
- 分享管理页脱离 `ApplicationLayout`（去掉会话 rail）后补独立顶栏（品牌+通知+账户）

### 遗留（显式未做）
- 反馈附件（≤5 拖放）：设计已列，本轮弹窗只收了 kind/message/context；附件需后端上传通道，待议
- Grok 收银台左右分栏：现有 `pay-qr-dialog` 为链接式，分栏化待下一轮
- 设置 modal 的「升级 Plus」横幅（D-F 促销条）：未实现，待议
