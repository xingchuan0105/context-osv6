# Chat 唯一入口 · 项目（知识库）左栏 · 右侧内容源/笔记面板 — Review 与设计

**日期**: 2026-09-27
**状态**: 待评审（实现前必须先修订 `PRODUCT_IA.md`，见 §9）
**关联**: `PRODUCT_IA.md`（导航权威，本次为其修订输入）· T7（Workspace 为唯一持久知识容器）· `2026-09-27-icon-system.md` · `docs/plans/2026-09-02-chat-first-conversation-workspace-design.md`

---

## 1. 需求复述

用户提出的产品形态（参照 Grok 左栏截图：主导航 → 项目 + 新建 → 会话列表）：

1. **Chat 是唯一入口**：文件上传与文件对话发生在 chat 内，与所有 chatbot 一致；
2. **左边栏**：会话记录之上放"项目"分区，可新建项目；
3. **项目 = 知识库**：点击项目弹出右边栏（内容源管理 / 笔记管理）；
4. **项目排序**：按最近活跃；
5. **自动起名**：首 query 截断命名，可自定义改名；
6. **操作按钮统一**：设计/规范/大小/图标与文字一致；
7. 本阶段只做 review 与设计文档，不动实现。

## 2. 现状 Review

### 2.1 信息架构

| 现状 | 位置 |
|---|---|
| `/chat` 个人快速聊天，左栏 = 新建对话 + "工作区"链接 + 全部会话混排列表 | `chat_page.rs:503-545` |
| `/dashboard/:id` 工作区壳（workbench）：自有会话栏 + 搜索 + 置顶/删除 + 右侧 `SidePanel`（资料/笔记双 tab）+ 内嵌 `ChatPage` | `workspace_workbench.rs` |
| `/dashboard` 工作区总览（卡片网格 + 新建工作区表单） | `dashboard_overview.rs` |
| `ChatPage` 已接受 `knowledge_scope`/`selected_scope` props，`ChatParams` 已含 `workspace_id` 字段——**结构已为"项目内嵌聊天"预留** | `chat_page.rs:24-38,76-83` |
| PRODUCT_IA 现行契约：`/chat` 无知识库入口（J0），持久问答在 `/dashboard/:id`（J1）——**本次需求是一次有意的 IA 修订** | `PRODUCT_IA.md:21-22,163` |

结论：目标形态的 ~90% 已存在于 workbench，缺的是"项目进 chat 左栏"这个壳合并，不是新子系统。

### 2.2 数据与契约

| 能力 | 现状 | 缺口 |
|---|---|---|
| 项目实体 | `Workspace`（id/title/description/timestamps/document_count/status_summary/shared） | 无——T7 已定义 Workspace 为唯一持久知识容器，"项目"只是产品面名称，**不新建实体** |
| 项目列表排序 | `list_workspaces` SQL `order by updated_at desc`，`updated_at` 仅元数据编辑时 bump | **活跃排序不成立**：会话消息、文档上传、笔记变更都不触碰 workspace.updated_at |
| 项目创建 | `CreateWorkspaceRequest.name` 必填非空（`name_required`） | 自动起名机制要求"先建后命名"→ name 需可空 |
| 项目改名 | `UpdateWorkspaceRequest{title,description}` + PATCH 已存在 | 无 |
| 会话→项目归属 | `CreateChatSessionRequest.workspace_id` 已支持；`list_sessions(Some(ws))` 已支持过滤 | `update_session` 只接受 title/pinned——**无"移入项目"端点**（PRODUCT_IA 已列此 canonical 动作） |
| 会话自动命名 | 已上线：`derive_session_title` 在首 turn 持久化后回填 title（首行、折叠空白、40 字截断） | 无 |
| 会话列表 | `list_sessions(None)` 返回用户全部会话（个人+项目混排，`pinned desc, updated_at desc`）；chat 侧栏即此列表，项目会话带 workspace 标签、点击跳 `/dashboard/:id?session=` | 跳转会离开 chat 壳，需改指项目内路由 |
| 文件对文件对话 | 轮内附件已存在（≤5 文件/20MiB，仅当轮上下文，不入索引——J0 语义）；项目资料=索引化 sources，走 workbench 上传链路 | 语义正确，缺"chat 内进项目资料管理"的入口 |
| 右侧面板 | `SidePanel` 通用组件（宽屏并排 dialog，<1200px 自动 `showModal`），workbench 已实现 sources/notes 两 tab 全套 CRUD + 上传 | 无——提升复用即可 |

### 2.3 按钮体系现状

40+ 个各自为政的按钮/行/动作类名（`app-icon-button`、`chat-action-button`、`rail-session-action`、`dashboard-btn-*`、`workbench-panel-entry`、`pub-btn`、`admin-panel-btn`…），尺寸、hover 揭示、图标用法互不统一。会话行操作刚统一为 `rail-session-item` + `IconView` 模式（hover/focus-within 揭示），可作为规范化基底。

### 2.4 Drift / GAP 清单

1. **双壳并存**：`/chat` 与 `/dashboard/:id` 是两套壳（两套左栏、两种顶栏），Grok 是单壳三段式。
2. `chat-workspace-banner` 裸显 workspace UUID。
3. 项目会话在 `/chat` 列表可点，但点击跳离 chat 壳去 workbench。
4. 项目"最近活跃"排序无实现（见 2.2）。
5. 项目无自动命名路径（name 必填）。
6. 会话无"移入项目"能力（IA 已承诺）。
7. 按钮体系碎片化（2.3）。
8. `ChatParams.workspace_id` 在 `/chat` 路由下恒为 None——只被 `/dashboard/:id` 内嵌复用时填充；合并后该字段自然生效。

## 3. 词汇与实体映射

| 产品面（UI/文案） | 领域/持久层 | 说明 |
|---|---|---|
| 项目 / Project | `Workspace` / `workspaces` 表 | 纯 UI 重命名。后端标识、API 路径、事件名一律保持 `workspace`；i18n 文案 zh=项目、en=Project |
| 内容源 / Sources | `Document` + `workspace_document_bindings` | 不变 |
| 笔记 / Notes | workspace notes | 不变 |
| 会话 / Chat | `ChatSession`（`workspace_id` 可空） | `None`=个人会话；`Some`=项目会话 |
| 轮内附件 | `TurnAttachment` | 不变：仅当轮上下文、不索引（J0） |

## 4. 目标信息架构

### 4.1 壳布局（单壳混排三段式，对齐 Grok）

```text
┌─ NavigationRail ─────────────┬─ 顶栏(上下文) ──┬─ SidePanel(右) ──┐
│ 品牌          🔍搜索 ⠿折叠    │                │ [资料|笔记] tabs │
│ 主导航(聊天/…图标+文字)        │                │  来源列表/上传   │
│ [+ 新对话]                   │   聊天画布      │  笔记列表/编辑   │
│ 项目                [+ 新建] ▾ │                │                │
│   ▾ 项目A                    │                │                │
│       └ 会话a1 会话a2 …      │                │                │
│   ▸ 项目B                    │                │                │
│ 聊天                        ▾ │                │                │
│   个人会话1 个人会话2 …        │                │                │
│ 账户                          │                │                │
└──────────────────────────────┴────────────────┴────────────────┘
```

- **搜索入口在 rail 头部**（Grok 同款：与折叠钮并列的单个图标按钮），不在分区内放搜索框——点击或 `Cmd/Ctrl+K` 唤起全局搜索面板（§5.3）。

- **混排单栏**：项目分区在上、聊天分区在下；**两级折叠**——分区标题可折叠整区；每个项目行有 chevron，展开后其下嵌套该项目自己的会话列表（缩进一级）。
- **归属规则**：`workspace_id = null` 的会话只出现在"聊天"分区；项目会话只嵌套在对应项目下，不重复出现在聊天分区——与 Grok 一致。
- 项目项视觉：chevron + `Icon::Workspace` + 名称 + 副行（资料数 / 最近活跃相对时间）+ 行内动作（展开态 hover 揭示：改名/删除入溢出菜单）；`aria-current` 标记当前项目、`aria-expanded` 标记折叠态，折叠偏好持久化到 localStorage。
- 会话行沿用现有渲染与 hover 行内操作（置顶/删除/改名）；嵌套会话行缩进、无项目标签。
- 数据：单次 `list_sessions(None)` 拉取全部会话，前端按 `workspace_id` 分桶（个人桶 = null，其余挂各项目）——无需新端点。

### 4.2 路由模型

```text
/chat                              个人上下文（登录默认；左栏全量混排）
/chat/:session_id                  指定个人会话
/chat/p/:project_id                项目上下文 = 项目新对话 + 右栏默认开 sources
/chat/p/:project_id/:session_id    项目内指定会话
/dashboard                         → 并入侧栏：总览页退役，重定向 /chat
/dashboard/:id                     → 重定向 /chat/p/:id
/dashboard/:id/share[...]          → 保持 canonical（分享中心是对象页，非入口；项目溢出菜单/面板头部可达）
/shared/...                        → 不变（访客面）
```

- `ChatParams{session_id,workspace_id}` 已能承接 `/chat/p/:workspace_id[/:session_id]`，`route_workspace_id` 绑定逻辑零改动。
- 项目会话深链/旧链接 `/dashboard/:id?session=:sid` → 重定向 `/chat/p/:id/:sid`。
- 选中项目后 `switch_to_workspace` 绑定沿用现有 Effect；`knowledge_scope`/`selected_scope` 由项目面板状态供给（同 workbench 现状）。

### 4.3 交互语义

| 动作 | 结果 |
|---|---|
| 点项目行（名称区） | 进入项目上下文（`/chat/p/:id`）+ 右栏打开 sources tab；项目自动展开显示其会话 |
| 点项目行 chevron | 仅折叠/展开该项目嵌套会话列表，不切上下文 |
| 分区标题「项目」「聊天」 | 折叠/展开整区，状态持久化 |
| rail 头部搜索图标 / `Cmd/Ctrl+K` | 打开全局搜索面板（§5.3） |
| 点嵌套项目会话 | `/chat/p/:pid/:sid` |
| 点个人会话 | `/chat/:sid`（不变语义） |
| 「+ 新对话」（顶部） | 当前上下文归属：项目内→项目会话；个人→个人会话（`CreateChatSessionRequest.workspace_id` 已有） |
| 项目行溢出菜单 | 改名 / 分享（→`/dashboard/:id/share`）/ 删除（含确认） |
| 会话行操作 | 置顶/改名/删除（现状），P2 加「移动到项目」 |
| Composer 附件 | 一律轮内上下文（不变）；不做"附件入库为资料"——索引化资料唯一入口是面板上传 |

## 5. 专项设计

### 5.1 项目"最近活跃"排序

`updated_at` 不含子对象活动，采用**计算列**而非新增物化列（避免写扇出与失同步）：

```sql
last_active_at = greatest(
    n.updated_at,
    (select max(s.updated_at)   from chat_sessions s      where s.workspace_id = n.id and s.owner_user_id = n.owner_user_id),
    (select max(d.created_at)   from documents d join workspace_document_bindings b on b.artifact_id=d.id where b.workspace_id=n.id and d.status not in ('deleting','deleted')),
    (select max(t.updated_at)   from workspace_notes t    where t.workspace_id = n.id),
    n.created_at)
order by last_active_at desc
```

- 活跃定义：会话新消息/改名/置顶、资料上传与状态流转、笔记增改、项目元数据编辑。
- `list_workspaces` 响应增加 `last_active_at` 字段（UI 副行复用）。
- 用户项目量级小，lateral join 成本可接受；出现性能问题再考虑物化列（记录为已知升级路径）。

### 5.2 自动起名

| 对象 | 机制 | 现状/改动 |
|---|---|---|
| 会话 | 首条用户消息 → `derive_session_title`（首行、空白折叠、40 字截断 `…`） | **已实现**，无需改动 |
| 项目 | `CreateWorkspaceRequest.name` 改为可选；空名创建 → `title` 存空串，UI 显示占位「未命名项目」。该项目内首个会话完成首轮命名时，若项目 `title` 仍为空 → 同一份派生标题回填项目 title | 后端小改：`create_workspace` 放开非空校验 + `persist_chat_execution` 命名分支联动 workspace |
| 手动改名 | PATCH title（已有端点） | title 非空即永不再自动覆盖——手动优先天然成立，无需标志位 |

### 5.3 全局搜索面板（rail 头部入口，Grok 同款）

- **入口**：rail 头部 `Icon::Search` 图标按钮（与折叠钮并列）+ `Cmd/Ctrl+K` 快捷键——同一打开路径，两入口等价。
- **形态**：居中 modal palette（input + 分组结果列表），非分区内嵌搜索框；Esc/点击遮罩关闭，焦点管理走原生 dialog。
- **范围与分组**：结果分两组——「项目」「会话」；数据源为已加载的 `list_workspaces` + `list_sessions` 内存分桶，**客户端本地过滤**（title/名称包含匹配，大小写不敏感），不新增搜索端点。
- **命中行为**：选中项目 → `navigate /chat/p/:id`；选中个人会话 → `/chat/:sid`；选中项目会话 → `/chat/p/:pid/:sid`。导航后面板关闭。
- **键盘**：↑↓ 移动、`Enter` 跳转、`Esc` 关闭；`role=listbox`/`aria-activedescendant` 标准组合框语义。
- **空态**：无命中显示「无结果」一行；未输入时默认列出最近 5 条会话 + 最近活跃项目。
- 原 workbench 会话搜索框随壳合并下线，统一由本面板承接；PRODUCT_IA 的 Cmd+K 条目由此落地。

### 5.4 右侧面板

- 复用 `SidePanel` 与 workbench 的 sources/notes tab 内容——**把 `workspace_workbench.rs` 内的面板组件提取为共享组件**（如 `components/project/project_panel.rs`），chat 壳在 `route_workspace_id.is_some()` 时渲染；`/dashboard/:id` 变重定向后无双壳维护。
- 面板状态建议入 URL（`?panel=sources|notes`），刷新/深链可恢复；关闭剥离 query。
- 资料 tab：上传（多选、进度、状态徽标 pending/processing/ready/failed）、勾选范围（驱动 `selected_scope`）、删除、重试。
- 笔记 tab：列表/新建/编辑/删除，离开未保存确认（沿用 IA 规定）。
- 窄屏 <1200px 由 `SidePanel` 自动降级 `showModal`（原生 dialog 焦点管理）。

### 5.5 操作按钮系统（`cos-btn` 体系，全仓一次收敛）

**目标**：一种按钮只有一种实现。41 个存量类名全部收敛到下列构件，旧类名清零并加防回归守卫。

#### 5.5.0 参考规范选型

| 层 | 锚点 | 采用内容 |
|---|---|---|
| 架构模型 | **shadcn/ui**（Radix + `cva` 的 `variant×size` 正交轴） | `kind`(primary/ghost/danger) × `size`(sm/md/icon) 两轴建模，修饰符是 CSS 落法 |
| 交互/无障碍 | **WAI-ARIA APG** | button / disclosure(`aria-expanded`) / menu-button(`aria-haspopup=menu`+方向键) / toolbar 模式 |
| 触控目标 | **WCAG 2.2 AA 2.5.8**（≥24px）+ M3 移动端 44dp | 桌面致密档 28px；<768px 触控档升 40px |
| 密度范式 | Linear / VS Code 行内揭示 | 沿用 `rail-session-item` 已验证模式 |
| 图标 | `icons.rs` 自家 16px viewBox 约定 | 不外引图标库 |

**组件契约优先**：不发裸 CSS 类给业务代码拼——落地为 Leptos 组件 `CosButton`/`CosIconButton`/`CosMenuItem`，`kind`/`size` 为枚举 prop、icon-only 时 `aria_label` 必填、`loading` prop 内置定宽 spinner；**`href` prop 渲染 `<a>`、`on:click` 渲染 `<button>`**——导航型与动作型语义分流（顺带修复现存 `<a>` 当按钮用的问题）。CSS 类是组件实现细节，禁名单守卫兜底防绕过。

#### 5.5.1 Token 层（`components.css` CSS 变量）

```css
--cos-btn-h: 32px;            /* 默认高度 */
--cos-btn-h-sm: 28px;         /* 行内/致密高度 */
--cos-btn-h-lg: 44px;         /* 触控档/主 CTA */
--cos-btn-px: 16px;           /* 横向 padding（§9.1「8px 16px 起步」） */
--cos-btn-font-size: 13px;
--cos-btn-gap: 6px;           /* 图标-文字间距 */
--cos-btn-icon-size: 16px;    /* 按钮内图标统一尺寸 */
--cos-icon-btn-size: 32px;    /* 工具栏图标按钮 */
--cos-icon-btn-size-sm: 28px; /* 行内图标按钮 */
```

颜色不新增 token——复用现有 accent/danger/fg/muted 变量，**视觉风格不变，只统一几何与交互**。

#### 5.5.2 构件层

| 构件 | 类名 | 规格 | 用途 |
|---|---|---|---|
| 文字按钮 | `.cos-btn` | h32 · px16 · pill · 13px · surface 底+描边 | 次级动作（取消/返回/次入口） |
| 主按钮 | `.cos-btn--primary` | `.cos-btn` 修饰符 + `--cos-cta-bg` 实底 | 确认/提交/新建 |
| 危险按钮 | `.cos-btn--danger` | `.cos-btn` 修饰符 + danger 配色 | 删除/撤销类文字按钮 |
| 图标按钮 | `.cos-icon-btn` | 32×32 · 图标16 · `aria-label` 必备 | 工具栏/rail 头部 |
| 行内图标按钮 | `.cos-icon-btn.cos-icon-btn--sm` | 28×28 · 图标16 | 行内动作 |
| 危险图标按钮 | `.cos-icon-btn--danger` | 修饰符 + danger 配色 | 行内删除 |
| 致密文字按钮 | `.cos-btn.cos-btn--sm` | h28 | 表单内联动作 |
| 行内动作组 | `.cos-row-actions` | 默认隐藏，行 hover/focus-within 揭示；内含 `cos-icon-btn--sm` | 会话/项目/资料/笔记/日志等所有行 |
| 静态按钮组 | `.cos-btn-row` | gap 8 横排、右对齐基准 | 表单页脚/弹窗动作/区块头部 |
| 菜单项 | `.cos-menu-item` | h32 · px12 · 图标16 + 文字（或纯文字） | 溢出菜单、账户菜单、通知项 |

#### 5.5.3 使用规则

1. 图标唯一来源 `IconView`；禁 emoji/内联 svg；图标+文字按钮图标在前、gap 6px。
2. `cos-icon-btn` 必备 `aria-label`（`title` 兼作 tooltip）；文字按钮不强制。
3. 五态统一：`hover`/`focus-visible`/`active`/`disabled`/`loading`（disabled 降透明度禁事件；loading 内部 spinner 不换宽度）。
4. **行内操作一律 hover/focus-within 揭示**（所有行：会话/项目/资料/笔记/日志/成员），常显动作只允许每行一个主点击区。
5. 低频/危险次级动作（改名/分享/删除/移出）收溢出菜单（`cos-menu-item`）；删除保持既有确认弹窗，仅换按钮样式。
6. 行本体（`rail-session-item`/`rail-doc-item`/`rail-note-item`/`chat-file-item`/`shared-source-item`/`share-log-item`/`admin-*-row`）保留语义类名，但几何引用同一组 token（行高/padding/间距），不产生新按钮类。
7. 文字+图标 vs 图标-only：首屏主入口（新对话/新建项目/保存）用文字+图标；重复行内动作用图标-only。

#### 5.5.4 存量 → 目标全量映射

| 存量类 | 归并入 |
|---|---|
| `app-icon-button` | `.cos-icon-btn` |
| `chat-action-button` / `chat-message-actions` 内按钮 | `.cos-icon-btn`（消息行挂 `.cos-row-actions`） |
| `rail-session-action` / `rail-doc-delete` / `rail-note-delete` / `chat-file-action` | `.cos-icon-btn--sm`（删除加 `--danger`） |
| `chat-new-chat` / `rail-btn-new-note` / `dashboard-create-btn` | `.cos-btn`（文字+图标） |
| `dashboard-btn-confirm` / `auth-submit-btn` | `.cos-btn--primary` |
| `dashboard-btn-cancel` | `.cos-btn` |
| `workbench-panel-entry` / `dashboard-header-btn` | `.cos-btn`（文字+图标） |
| `settings-btn-revoke` / `settings-logout-btn` | `.cos-btn`（revoke 加 `--danger`） |
| `admin-panel-btn` / `admin-pager-btn` | `.cos-btn` / `.cos-btn--sm` |
| `pub-btn` | `.cos-btn` / `.cos-btn--primary`（按视觉权重） |
| `app-menu-item` / `app-notify-item-btn` | `.cos-menu-item` |
| `dashboard-modal-actions` / `rail-note-form-actions` / `dashboard-card-actions` / `admin-actions` / `dashboard-header-actions` / `app-context-actions` / `pub-btn-row` / `success-actions` / `topup-action-row` / `paywall-actions` / `invite-action-box` / `desktop-buy-actions` / `chat-composer-actions` | 容器统一为 `.cos-btn-row`（静态组）或 `.cos-row-actions`（行内揭示组），内部按钮换对应构件 |
| `chat-session-item`/`rail-session-item`/`rail-doc-item`/`rail-note-item`/`shared-source-item`/`share-log-item` 等行类 | 语义类名保留，几何换 token |

#### 5.5.5 防回归

- web-ui 测试新增**禁名单守卫**：扫描 `crates/web-ui/src/**/*.rs`，断言旧类名集合不再出现（复用现有 i18n/style 守卫测试机制）。
- 迁移按"构件先行、逐面替换"：先在 `components.css` 落地 token+构件并替换一个面作样板（建议会话行，已是基线），其余面批量跟进，最后一次提交删旧类并启用守卫。

### 5.6 状态完整性（每面必备）

| 面 | loading | empty | error+retry | 未认证 |
|---|---|---|---|---|
| 项目列表 | skeleton/提示行 | 「新建第一个项目」引导 | inline 错误 + 重试按钮 | 登录提示（同会话区现状） |
| 会话列表 | 沿用现状 | 沿用现状 | 沿用现状 | 沿用现状 |
| 资料 tab | 列表加载态 | 空态 + 上传引导 | 失败徽标 + 重试/删除 | 面板不渲染（项目面需登录） |
| 笔记 tab | 同上 | 空态 + 新建 | 保存失败提示 + 保留草稿 | 同上 |
| 面板整体 | — | — | 项目详情加载失败 → 面板内错误块 | — |

### 5.7 并发与刷新

- 沿用前端刷新代际守卫（stale 响应丢弃），项目/会话/资料/笔记四路各自 generation 计数。
- 流结束（`spawn_refresh_sessions` 现有时机）同时刷新项目列表——活跃排序此时才变化，避免流式中途重排跳动。
- 重命名/删除/置顶走乐观局部更新 + 失败回滚，沿用 workbench 现状语义。
- 面板打开期间的项目删除 → 关闭面板、回 `/chat`、列表刷新。

## 6. 后端改动面

| 改动 | 位置 | 量 |
|---|---|---|
| `list_workspaces` SQL 增加 `last_active_at` 计算与排序 | `storage-pg/src/workspaces.rs` | 小 |
| `Workspace` 契约 + `last_active_at` 字段 | `contracts/src/workspaces.rs` | 小 |
| `create_workspace` 放开 name 非空（允许空 title） | `app-documents/src/workspaces.rs` | 小 |
| 首轮命名联动项目 title（项目 title 空时回填） | `app-chat` 命名分支（`derive_session_title` 调用点） | 小 |
| `UpdateChatSessionRequest` + `workspace_id`（移入/移出项目，目标归属校验） | contracts + `sessions.rs` + pg | 中（P2，可后置） |
| 其余 API | 零改动 | — |

## 7. 前端改动面

| 改动 | 位置 |
|---|---|
| 新增路由 `/chat/p/:workspace_id[/:session_id]`；`/dashboard`、`/dashboard/:id` → 重定向 | `app.rs`、`routes.rs` |
| Chat 左栏改两段式混排：「项目」分区（项目行 + chevron + 嵌套会话桶 + 新建/溢出）在上，「聊天」分区（个人会话）在下；两级折叠 + localStorage 持久化 | `chat_page.rs` 侧栏、新 `rail_projects` 组件 |
| `workspace_workbench.rs` 面板内容提取为共享 `project_panel`；chat 壳按 `route_workspace_id` 渲染 | 新组件 + chat_page |
| 项目项组件（名称/副行/溢出菜单/aria-current） | 新小组件 |
| rail 头部搜索图标 + 全局搜索面板（modal palette，本地过滤项目/会话） | `navigation.rs` + 新 `search_palette` 组件 |
| `cos-btn`/`cos-icon-btn`/`cos-row-actions` 规范落 `components.css` + 逐面迁移 | `components.css` 等 |
| i18n：项目分区键（新建/占位名/搜索/空态/面板 tab 复用 workbench 键） | `messages.json` |
| `chat-workspace-banner` 裸 UUID → 项目名（或随壳合并移除） | `chat_page.rs` |

## 8. 保留不变的边界

- T7：Workspace 仍是唯一持久知识容器；"项目"不改实体。
- J0：个人 chat 附件仅当轮上下文，不索引、不自动入库。
- 分享中心/分析/邀请等 `/dashboard/:id/*` 对象页 canonical 不动。
- 未登录访客分享页 `/shared/*` 不携带项目面。
- MCP/用户自有 agent 边界不变。

## 9. 实施顺序（每步可独立验收）

1. **PRODUCT_IA.md 修订**（规则要求先于代码）：J1 入口改述为"chat 壳内项目上下文"；路由表更新；新增 `/chat/p/*`；`/dashboard` 与 `/dashboard/:id` 标注为重定向，对象页（share/analytics）保留 canonical；侧栏结构改为"项目（嵌套会话）+ 聊天"混排。
2. 后端：`last_active_at` 排序 + name 可空 + 项目首轮自动命名（连带契约与单测）。
3. 前端：chat 左栏两段式（项目分区含嵌套会话 + 聊天分区）+ 折叠持久化 + rail 头部搜索图标与全局搜索面板（§5.3）+ `/chat/p/*` 路由 + workbench 面板提取合并 + `/dashboard/*` 列表/工作台路由重定向。
4. **按钮系统全仓收敛**（§5.5，不改视觉风格）：构件+token 先行 → 会话行样板 → 逐面替换全部 41 类 → 删旧类 + 禁名单守卫上线。
5. P2：会话移入项目（`UpdateChatSessionRequest.workspace_id`）。

## 10. 验证计划

- `mbx test -p storage-pg --lib`：`list_workspaces` 活跃排序（构造会话/文档/笔记活跃后断言次序）。
- `mbx test -p app-chat --lib`：空 title 项目首轮自动回填、手动改名后不再覆盖。
- `mbx test -p web-ui --lib`：侧栏两段式渲染与会话分桶（个人/项目归属正确）、两级折叠状态与持久化、项目项 `aria-current`/`aria-expanded`、面板 open/close、i18n 键齐全。
- `mbx check --target wasm32 -p web-sdk -p web-ui`。
- 验收清单：新建项目→首 query 自动命名→活跃排序前移→点项目开右栏→传资料→勾选限定→项目会话→改名→删除；响应式 <1200 面板 modal、<768 抽屉。

## 11. 已决事项 / 开放问题

**已决**（含用户 2026-09-27 确认）：
- 项目 = Workspace UI 命名，不新建实体。
- 合并方向：workbench 能力并入 chat 壳；`/dashboard` 总览页退役并入侧栏，`/dashboard/:id` 退役为重定向——无独立工作台/总览页面。
- 会话归属：项目会话嵌套挂载在对应项目下；个人会话挂"聊天"分区——不混排重复。
- 折叠模型：分区标题 + 项目行两级折叠，偏好持久化。
- 活跃排序走 SQL 计算列，不增物化列。
- 项目自动命名 = name 可空 + 首轮回填，手动改名永续优先。
- 不做"附件入库为资料"快捷动作——索引化资料唯一入口是面板上传（J0 附件语义不变）。
- 按钮系统全仓一次收敛（§5.5）：41 个旧类名清零、行内操作 hover 揭示推广到所有行、禁名单守卫防回归。

**开放**：
1. 「移动到项目」会话动作排期（契约已列入，建议随按钮规范化同批做）。
