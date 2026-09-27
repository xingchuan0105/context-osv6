# Context OS 图标体系设计（Leptos 前端）

状态：设计定稿，待落地。范围：`frontend_rust`（web-ui / web-server / assets）。品牌基线见 `STYLE_BASELINE.md` §3.1；本文件只定义图标系统与 Logo 的工程集成，不改动既有色彩、字阶、动效 token。

## 1. 现状审计

| 现状 | 位置 | 问题 |
|------|------|------|
| 11 个手绘内联 `<svg>` | `chat_page.rs` ×2、`chat_composer.rs` ×3、`navigation.rs` ×3、`turn_attachment_tray.rs`、`usage_page.rs`、`workspace_analytics.rs` | 无组件、无命名、无清单；同一语义（workspace 文件夹）在两个文件各写了一份 path；新增图标只能复制粘贴 |
| 品牌位是纯文本 `"Context-OS"` | `navigation.rs:95`、`public_layout.rs:10`、`public_site_header.rs:39` | mark 资产存在但 UI 不用；违反 `STYLE_BASELINE` §3.1「`.cos-brand-lockup` 横排 mark + 字标」 |
| 无 favicon | shell `<head>` 无 `<link rel="icon">` | 浏览器标签页无标识 |
| Thinking 指示 | `base.css` 的 `cos-thinking`（accent 脉冲点）与 streaming spinner（`cos-spin` 圆环） | CSS 已实现，但没有品牌化：通用圆点/圆环，与产品语言无关 |
| 描边规范 | 现有图标 `viewBox 24`、`stroke="currentColor"`、`stroke-width 1.5` | 规范本身合理（细线风），但没有写成约定，新增图标参数靠抄 |

## 2. 资产来源

- **产品 mark（Context OS）**：`assets/brand/context-os-mark.svg`，与 VPS `/var/www/context-os-landing/brand/` 同源（双弧 + 节点圆点，plate `#26251e`、node `#f54e00`）。产品面唯一 mark。
- **品牌母标（ContextLM）**：`contextlm-mark.svg`（开口 C + 橙点），仅在 VPS landing 使用；涉及「ContextLM 旗下」露出（页脚、法务）时引入仓库，产品导航不混用。
- **og.png**：VPS landing 的社交图，本次不动。

## 3. 设计原则

对齐主流线性图标系统（Lucide / Heroicons outline）的最小公约数，按本仓库「最简可用」裁剪：

1. **单一几何规范**：`viewBox="0 0 24 24"`、`fill="none"`、`stroke="currentColor"`、`stroke-width="1.5"`、`stroke-linecap="round"`、`stroke-linejoin="round"`。线宽固定 1.5，不做 1.5/2 双轨——现视觉就是细线，统一即规范。
2. **`currentColor` 唯一着色**：图标继承文字色，hover/active/disabled 由 CSS 控制；品牌色只允许出现在品牌 mark 与 thinking 节点两处。
3. **三档尺寸**：`16`（行内/列表）、`20`（图标按钮默认）、`24`（强调位）。组件 `size` prop，CSS 触达区与视觉尺寸解耦（触达仍按 `STYLE_BASELINE` 圆形热区）。
4. **语义命名，按功能归类**：名字表达「用途」不表达「形状」（`Icon::Send` 不叫 `ArrowUp`），同一语义全站同一图标。
5. **可访问性内置**：装饰图标 `aria-hidden="true"`（默认）；独立表意的图标按钮由**按钮**承担 `aria-label`（i18n），svg 本体不加 label。禁止图标裸奔当按钮。
6. **SSR/水合零成本**：内联 SVG 直接随 SSR HTML 输出，无请求、无闪烁、无 JS 依赖——不用外部图标字体、不用运行时 sprite fetch。

## 4. 技术形态

`crates/web-ui/src/components/icons.rs` 单文件：

```rust
pub enum Icon { Chat, Workspace, Send, Stop, /* …见 §5 */ }

#[component]
pub fn IconView(kind: Icon, #[prop(default = 20)] size: u16) -> impl IntoView {
    // <svg viewBox="0 0 24 24" width=size height=size fill="none"
    //      stroke="currentColor" stroke-width="1.5"
    //      stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
    //     {kind.paths()}   // 每个 variant 返回其 <path>/<rect>/<circle> 片段
    // </svg>
}
```

- 调用方：`view! { <IconView kind=Icon::Send/> }`。图标即枚举，删图标 = 删 variant（编译期找全引用，无死图标）。
- 品牌 mark 单独组件 `ContextOsMark(size)`：`plate` 与 `ink` 用主题 token（亮=暖墨/米白、暗=纸白/近黑），node 用 `--cos-accent`，满足 §3.1「随主题」要求；静态 `brand/context-os-mark.svg` 保留给 favicon 与外链引用。
- 不引入 icon font、不引入 sprite `<use>`（Leptos SSR 下无收益，多一次请求与 id 管理）。

## 5. 图标清单

### 5.1 导航 / 功能

| Icon | 语义 | 覆盖位 |
|------|------|--------|
| `Chat` | 主对话 | 主导航（已有 path，迁） |
| `Workspace` | 工作区 | 主导航 / chat-workspaces（已有 path，迁、去重） |
| `Sidebar` | 侧栏折叠 | navigation-toggle / dismiss（已有 path，迁） |
| `Plus` | 新对话 / 新建 | new-chat、workbench 新建（已有 path，迁） |
| `Bell` | 通知 | notification-bell trigger（现无图标，补） |
| `User` | 账户 | account-menu trigger（补） |
| `Settings` | 设置入口 | account-menu / settings nav（补） |
| `Shield` | 管理控制台 | account-menu admin 项（补） |
| `Help` | 帮助 | account-menu help 项（补） |
| `Globe` | 语言切换 | language toggle（补） |
| `Theme` | 明暗切换 | settings/theme 控件（补，sun/moon 双态按 current theme 取一） |
| `Search` | 检索/搜索 | 会话搜索、workbench 过滤（补） |
| `Logout` | 退出登录 | account-menu（补） |

### 5.2 操作 / 点击

| Icon | 语义 | 覆盖位 |
|------|------|--------|
| `Send` | 发送 | composer（已有 arrow-up path，迁；语义名 Send） |
| `Stop` | 停止生成 | composer streaming（已有 fill 方块，迁） |
| `Retry` | 重试 | composer / message actions（已有 path，迁） |
| `Attach` | 附件 | composer 附件入口、attachment tray（已有 paperclip path，迁） |
| `Copy` | 复制答案 / copy pack | message_actions、API Access 面板（补） |
| `ThumbUp` / `ThumbDown` | 反馈 | message_actions（补——现无图形） |
| `Pin` | 钉选源 | workbench pin（补） |
| `Pencil` | 重命名/编辑 | workbench rename、note（补） |
| `Trash` | 删除 | workbench delete（补） |
| `Close` | 关闭 | dialog / notification close / toast（补） |
| `Download` / `Upload` | 导入导出 | workbench 上传、桌面下载（补） |
| `Share` / `Link` | 分享 / 复制链接 | share 面板（补） |
| `Key` | API 密钥 | API Access、providers（补） |
| `Eye` | 预览/可见性 | share 公开态（补） |
| `Check` | 完成/已复制 | copy 成功瞬时态（补） |

### 5.3 链接 / 方向

| Icon | 语义 | 用法 |
|------|------|------|
| `ChevronDown` / `ChevronRight` | 展开、折叠组 | workbench 分组、details 类控件（补） |
| `ArrowRight` | CTA「→」文字后缀 | help_page 等 `→` 字面量统一换图标（替换现有 6 处手写箭头字符） |
| `External` | 外链新窗口 | 营销/legal 外链（补，配 `rel=noopener`） |
| `ArrowLeft` | 返回 | admin 返回应用、share 返回（补） |

### 5.4 状态 / 对象

| Icon | 语义 |
|------|------|
| `Spinner` | 进行中圆环（streaming、busy 按钮内）——CSS `cos-spin` 已存在，补图标版用于非 status-line 场景 |
| `Thinking` | 见 §6 |
| `CheckCircle` / `AlertTriangle` / `Info` / `XCircle` | toast、banner、page_status 四态 |
| `File` | 文档/附件行 |
| `Citation` | 引用来源 chip |
| `Model` | model_badge（补） |
| `Lock` | 私密/登录门控（composer-auth-gate 可配） |

清单即 `Icon` 枚举的初始 variant 集；实现时对照本表逐个落 path（Lucide 同源描边风格，path 可参 Lucide 几何改写为 1.5 线宽；版权上 Lucide 为 ISC，几何属通用表达）。

## 6. Thinking 图标

品牌化处理：取产品 mark 的 **accent 节点**（`#f54e00` / `--cos-accent` 圆点）为 thinking 徽标——脉冲呼吸（`cos-thinking` 1.2s 已有 keyframes）。

- `status-line` 前缀：把现有 `::before` 通用圆点换成节点脉冲（CSS 改动，已具备 token）。
- 独立 `Thinking` 图标 variant：三节点渐隐渐显（typing dots，节点造型对齐 mark 圆点），用于 streaming 尚未产出首 token 时的等待态与 workbench 处理中列表。
- streaming 中（已有内容流出）沿用 `cos-spin` 圆环；thinking（等待）用节点脉冲——两种状态视觉可区分，不用彩色转圈抢品牌色（§9.7 既有约束）。
- `prefers-reduced-motion` 下退化为静态节点（base.css 已整体降级动画，无需额外代码）。

## 7. Logo 落地

| 位 | 做法 |
|----|------|
| 主导航 / public header / share header | `ContextOsMark(size=20~24)` + 字标，套 `.cos-brand-lockup`（§3.1 既有类）；替换三处纯文本 `"Context-OS"` |
| favicon | shell `<head>` 加 `<link rel="icon" href="/brand/context-os-mark.svg" type="image/svg+xml">`（`context-os-mark.svg` 已在 site/brand，无需新资产；如需 ICO 兜底后续再出 32px 版） |
| 登录/注册页 | `ContextOsMark(size=40)` 居中于表单卡上方 |
| og/社交图 | 沿用 VPS `og.png`，不在本次范围 |

`ContextOsMark` 组件是唯一产品 mark 实现；静态 SVG 文件仅服务 favicon/外链场景。禁止第二份 path 拷贝（§3.1「任意站点私自换 path」的工程化约束）。

## 8. 迁移与验收

落地顺序（均为独立可验证切片）：

1. `icons.rs` + `IconView`/`ContextOsMark` 组件与 §5 全量 variant。
2. 替换 11 处既有内联 svg（机械替换，行为不变）。
3. 补缺：favicon link、brand lockup ×3、notification bell、account menu、message_actions thumbs、chevron、close 等（§5 标注「补」的位）。
4. `chat-status::before` 换节点脉冲；`Thinking` 进 workbench/chat 等待态。

验收口径：

- 视觉：导航、composer、message actions、workbench、notification 五处截图走查（明暗两主题）。
- a11y：所有图标按钮有 `aria-label`（i18n key）且 svg 本体 `aria-hidden`；Tab 可达、触达区 ≥44px（§STYLE_BASELINE 圆形热区）。
- 契约：`<html><head>` 含 icon link；SSR HTML 中 svg 带 `aria-hidden="true"`。
- 回归：`cargo check -p web-ui`（SSR+wasm32）+ fixture Playwright（图标位 `data-testid` 已存在，不改断言锚点）。

## 9. 明确不做

- 不做图标字体 / SVG sprite `<use>` / 运行时加载。
- 不做双色、渐变、插画型图标；空态插图沿用 §9.6「mark 简化版单色」。
- 不动 token、不动 `STYLE_BASELINE` 既有规范、不动桌面端。
- 不为每个页面单独造图标——清单外的新需求先复用现有 variant，确无对应再扩枚举（第二个真实用例才抽象）。
