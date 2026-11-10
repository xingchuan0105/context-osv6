# Astryx 0.7.11 隔离试点结论

日期：2026-11-10
基线：`4d707d2301b25ccbd29bd57a6a32fc03a6e2c8d6`
分支：`astryx-pilot-20261110`
路由：`/astryx-pilot`（静态预渲染、`noindex, nofollow`、无 canonical）

## 结论

**建议放弃生产采用。** 本地分支仅作为实验证据保存，不合并、不部署、不推送。

Astryx 能映射 Evidence Studio 的衬线标题、3px 控件、裁切标记、构造线、纸张层级与焦点，不需要改变艺术方向，也不需要 swizzle 或 StyleX source build。但本页只使用 Button、Card、Badge、Stack 四类普通视觉原语；相对原生 Why 宣传页，浏览器首屏实际引用资源增加 77,977 bytes gzip JS 与 40,179 bytes gzip CSS，没有相应的功能收益。

本结论不否定独立复杂交互的未来评估；普通营销内容不应为此承担 React 组件运行时、built theme、全量组件 CSS 和第二套 token 映射。

## 实施边界

- 固定 `@astryxdesign/core@0.7.11`、`@astryxdesign/theme-neutral@0.7.11`、`@astryxdesign/cli@0.7.11`、`@stylexjs/stylex@0.19.1`。
- 仅导入预构建 `reset.css`、`astryx.css`、`theme.css` 与 `@astryxdesign/theme-neutral/built`。
- 没有使用 main、canary、lab、StyleX source build 或 swizzle。
- 既有 `/`、`/en`、所有项目宣传页、canonical、JSON-LD 与生产源文件均未修改；新增代码只在本分支的 `app/astryx-pilot/` 与 npm 清单。
- 复用 Why 的公开宣传文案和流程，不调用模型，不虚构结果、指标或用户材料。

## 视觉映射

| 项目 | 实测结果 |
|---|---|
| 衬线标题 | 通过；计算字体栈含 Hedvig Letters Serif 与 Noto Serif CJK SC |
| 控件与纸张圆角 | 通过；Button 与 Card 均为 3px，主 CTA 高 48px |
| 裁切标记与构造线 | 通过；由试点普通 CSS 实现，桌面连接校样，手机转为连续阅读 |
| 纸张层级 | 通过；冷调纸面、白色校样、单一墨黑 band，阴影只用于纸张 |
| 焦点 | 通过；10 个交互元素均可 Tab 到达，滚动稳定后均进入视口，焦点为即时 3px 镉橙环 |
| 主题 | SSR `<html>` 同时含 `data-theme="light"` 与 `data-astryx-theme="neutral"`；hydration 后 runtime theme style 标签为 0 |

Neutral 会在 Theme provider 包装层重新声明 token。只覆盖 `:root` 会使主 CTA 回到 Neutral 黑底，并造成文字对比失败；最终只在 `[data-astryx-theme='neutral']` 作用域映射品牌 token，SSR html 与 provider 均命中同一规则。

## 构建与浏览器验证

- `npx tsc --noEmit`：通过。
- `npm run build`：通过；19 个页面全部静态生成。
- SSR HTML：H1、完整正文、两处主 CTA、校样与三个步骤均存在；试点没有 canonical，robots 为 `noindex, nofollow`。
- 禁用 JavaScript：上述内容与链接仍可读取和使用，正文长度 694 字；主题属性与 CSS 不依赖脚本注入。
- 320px、375px、1280px：`scrollWidth === innerWidth`，没有越界元素；320px 收起次要导航，导航不换行。
- 键盘：10/10 焦点停靠点通过；无页面脚本异常。
- Hallmark render：**0 FAIL、0 WARN、2 WAIVED**。两项 waiver 分别是安静行动收尾（77）与居中首屏的保留空白（79）；截图已人工核对。

## 实测成本

对照组是在同一 `4d707d2` 上用原始 npm lockfile 全新 `npm ci && npm run build` 的基线，避免把现有 pnpm node_modules 与试点 npm 解析差异计入 Astryx。

下表的“实际 JS/CSS”统计预渲染 HTML 引用且浏览器启动时请求的现代 JS（不含 noModule polyfill）与全部 CSS；raw 为构建产物 bytes，gzip 为 level 9，Brotli 为 quality 11。First Load JS 单列 Next build 输出，两种统计口径不混用。

| 路由 | Next First Load JS | 实际 JS raw / gzip / Brotli | 实际 CSS raw / gzip / Brotli |
|---|---:|---:|---:|
| 基线 `/` | 116 kB | 386,225 / 116,763 / 97,776 | 36,271 / 8,158 / 7,052 |
| 基线 `/projects/why` | 103 kB | 352,777 / 103,566 / 87,391 | 36,271 / 8,158 / 7,052 |
| `/astryx-pilot` | 156 kB | 597,534 / 181,543 / 156,102 | 296,977 / 48,337 / 40,347 |
| 试点减品牌首页 | +40 kB | +211,309 / +64,780 / +58,326 | +260,706 / +40,179 / +33,295 |
| 试点减 Why 宣传页 | +53 kB | +244,757 / +77,977 / +68,711 | +260,706 / +40,179 / +33,295 |

Next 的 156 kB First Load JS 不是本页全部启动网络成本。浏览器资源记录还包含 `596-*.js`（82,025 raw / 25,656 gzip bytes）；实际请求清单与逐文件压缩数据见证据目录。CSS 增量来自官方要求的预构建全量路径，即使只使用四个组件也不会按组件裁掉 `astryx.css`。

## 未解决问题

1. 只完成 Chromium/Hallmark 验证；未实测 Firefox、WebKit、Astryx Tier 2 浏览器，不能据此宣称完整跨浏览器或 WCAG 认证。
2. 未测量真实网络的 LCP、INP、CLS；本次只证明 SSR/no-JS、主题无运行时注入与构建产物成本。
3. Astryx 仍为 0.x；所有包需要同版升级并保留视觉回归。未执行升级或 codemod 验证。
4. Neutral 的作用域 token 是持续维护点；如果未来需要自定义主题，不能在本约束下靠 source build 解决。
5. Hallmark 完成 render 与人工截图检查，但未把其 house rules 当作完整产品评审，也未声称覆盖非 Chromium 的辅助技术矩阵。

## 证据

目录：`/tmp/opencode/astryx-pilot-evidence`

- `baseline-npm-build.log`、`pilot-build.log`
- `asset-measurements.json`、`browser-resources.json`
- `browser-verification.json`、`verify-browser.cjs`、`measure-assets.mjs`
- `astryx-pilot-ssr.html`、`baseline-home-ssr.html`、`baseline-why-ssr.html`
- `hallmark.log`
- `127.0.0.1-4173-astryx-pilot.html-1280x800.png`
- `127.0.0.1-4173-astryx-pilot.html-1440x900.png`
- `127.0.0.1-4173-astryx-pilot.html-1440-full.png`
- `127.0.0.1-4173-astryx-pilot.html-1920x1080.png`
- `127.0.0.1-4173-astryx-pilot.html-375.png`
- `pilot-320-full.png`、`pilot-no-js-375.png`、`pilot-keyboard-focus.png`

复现检查：

```bash
npm ci
npx tsc --noEmit
npm run build
npx @astryxdesign/cli --version
```

静态导出后可用任意本地静态服务器托管 `dist/`，再运行证据目录中的测量与浏览器脚本。试点不应部署到生产域名。
