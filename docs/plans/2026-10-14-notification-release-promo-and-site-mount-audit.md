# 2026-10-14 通知改版发布物料与站点挂载审计

范围：本波新特性的对外文案（朋友圈 + 主页通知），以及 contextlm.top 主页挂载审计与后续挂载计划。

## 一、本波特性（文案素材事实源）

- **项目资料管理**：资料行 `⋮` 菜单收纳「重命名来源 / 移除来源」；「按主题分组」一次调用把已编译六维文档标签聚成可折叠主题组，组名 AI 生成并持久化在项目上；组头勾选框一键圈选整组检索范围（含半选态）。
- **通知抽屉改版**：新增「全部标为已读」与「全部 / 未读」过滤；未读条目蓝点 + 底色区分；点击条目开详情弹窗看完整标题、正文、时间，打开即置读；列表正文两行预览，不再截断漏字。
- 配套修复：资料面板内部滚动、分组名左对齐、宽屏折叠按钮隐藏、定价页匿名可见。

## 二、朋友圈文案（两稿备选）

### 稿 A · 产品向

> Context OS 这周往前拱了一步：
>
> 项目资料多了个「按主题分组」——AI 读每篇文档已经编译好的六维标签，一次调用聚成带名字的可折叠组，分组结果存在项目上刷新还在；组头勾一下，整组进检索范围。
>
> 顺手把通知中心修成了正常水平：全部标为已读、全部/未读切换、未读蓝点，点开通知看全文（以前长正文会被截断漏字）。
>
> 知识工作台，细节都是活的 → contextlm.top

### 稿 B · 轻量向

> 给 Context OS 的资料栏加了个「按主题分组」：AI 读每篇文档的六维标签，自动聚成带名字的可折叠组，勾一个组就圈定一轮检索范围。通知中心也补齐了：全部已读、未读过滤、点开看全文。→ contextlm.top

## 三、主页通知文案

落地渠道说明：contextlm.top 主页没有公告位；「最新文章」区块（LatestPosts）自动拉取 Ghost 博客最近三篇。因此主页通知 = Ghost 文章一篇，发布后自动出现在主页。

### Ghost 文章草稿

**标题**：Context OS 更新：资料自动分组与通知抽屉改版

**正文**：

> 本周 Context OS 工作台更新两处。
>
> **项目资料·按主题分组**。资料栏新增「按主题分组」：对已编译的六维文档标签做一次聚类，把资料归成可折叠的主题组，组名由模型生成并保存在项目上——刷新或重开分组仍在，之后上传的资料自动尾随平铺。每组带勾选框，一键把整组圈进检索范围；资料行的重命名与移除收进了 `⋮` 菜单。
>
> **通知抽屉改版**。抽屉顶部新增「全部标为已读」与「全部 / 未读」过滤；未读条目带蓝点与底色，已读降灰；点击任意通知弹出详情，看完整标题、正文与时间，打开即置读——列表里正文只显示两行预览，长通知不再被截断丢字。
>
> 使用入口：项目 → 右侧资料栏；通知 → 左下角用户菜单 → 通知。

### 备选：主页横幅（若要更显眼）

landing 目前无公告组件；如需常驻曝光，可在 Hero/Navbar 下加一条可关闭的更新条（What’s new → 指向上面 Ghost 文章），工作量小但属 landing 仓库新组件。默认不建议——产品更新走 Ghost → LatestPosts 已可达。

## 四、服务器部署项目挂载审计

nginx 启用面 = `/etc/nginx/conf.d/*.conf`（sites-enabled 为空目录）。

| 站点 | 指向 | 主页挂载 | 状态 |
|---|---|---|---|
| contextlm.top / www | landing 静态站 | 主页本体 | ✅ |
| app.contextlm.top | 产品 + API | ✅（登录/CTA） | ✅ |
| blog.contextlm.top | Ghost + 静态页 | ✅（Studio·空间主页） | ✅ |
| sparklist.contextlm.top | 周报静态 | ✅（Studio） | ✅ |
| whyimright.contextlm.top | 辩论应用 | ✅（Studio） | ✅ |
| elo.contextlm.top | ELO 记分 | ✅（Studio） | ✅ |
| canju.contextlm.top | 象棋残局 | ✅（Studio） | ✅ |
| **wiki.contextlm.top** | Quartz wiki | ❌ | 部署在线，但 `auth_basic "Team Wiki"` 门控——外部访问 401，属**有意不公开** |
| **pricer.contextlm.top** | Pricer 定价系统（球馆/教培/会议室） | ❌ | **在线（200）但未挂载**；conf 只存在于服务器，未入库 |
| jev-relay / crw / pg / redis | 内部服务 | — | 正确不挂载（localhost/内部依赖） |

### 结论：两个未挂载项

1. **wiki.contextlm.top**——已部署、已门控。auth_basic 表明定位是团队内部 wiki，不挂主页是正确设计；无需动作，除非要改公开。
2. **pricer.contextlm.top**——已部署、在线、未挂载，且 conf 游离在仓库外（`/etc/nginx/conf.d/pricer.contextlm.top.conf`，仓库 `deploy/nginx/` 与 `NGINX_CONFS` 清单均无）。属治理缺口。

## 五、挂载计划

- [x] **Pricer 治理入库**：`pricer.contextlm.top.conf` 已拷入 `deploy/nginx/` 并加入 `NGINX_CONFS`（e24bf5de）。
- [x] **Pricer 挂载**：已挂 landing `Studio` 站点卡 + 侧项目列表（context-os-landing `9d14901`），公网 zh/en 均生效。
- [ ] **wiki 维持现状**：团队门控不挂载；如未来要公开，先去掉 auth_basic 再考虑挂载。
- [ ] **conf.d 卫生**：`conf.d/` 里 7 个 `.bak` 与 `context-os.conf.bak.*` 旧档建议归档移出 conf.d（不加载但易误读）。
- [ ] **物料发布**：朋友圈稿 A/B 选一发出；Ghost 文章按上面草稿发布，发布后自动进主页 LatestPosts。

## 六、验收

- Ghost 文章发布后 `contextlm.top` LatestPosts 出现该文（静态导出站点需重新构建 landing 才刷新文章列表——deploy-public-sites 走 `landing` 目标）。
- 若挂载 Pricer：`Studio.tsx` sites 数组 +1 卡片，`bash scripts/deploy-public-sites.sh landing` 后主页可点达。
- `NGINX_CONFS` 含 pricer 后，`ONLY_NGINX=1 APPLY_NGINX=1` 同步 diff 为空。
