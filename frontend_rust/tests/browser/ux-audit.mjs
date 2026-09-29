#!/usr/bin/env node
/**
 * ux-audit — 前端体验巡检工具（2026-09-29 前端 IA/UX 重构的量尺）
 *
 * 用法：
 *   node ux-audit.mjs                      # 全路由巡检（桌面+手机），打印汇总与违规
 *   node ux-audit.mjs --routes=chat,pricing # 只巡检指定路由（按 name 匹配）
 *   node ux-audit.mjs --no-fail            # 只出报告，不因违规返回非零（基线采集用）
 *   node ux-audit.mjs --baseline           # 写 results/ux-audit/report.json
 *
 * 依赖：本目录已安装的 @playwright/test；运行中的 web-server(3200) 与 fixture(3201)。
 * 退出码：存在阈值违规时为 1。
 */

import { chromium } from '@playwright/test';
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const WEB = `http://127.0.0.1:${process.env.POC_WEB_PORT || 3200}`;
const FIX = `http://127.0.0.1:${process.env.POC_FIXTURE_PORT || 3201}`;
const OUT = join(here, 'results', 'ux-audit');

const args = process.argv.slice(2);
const routeFilter = (args.find(a => a.startsWith('--routes=')) || '').replace('--routes=', '').split(',').filter(Boolean);
const noFail = args.includes('--no-fail');
const writeBaseline = args.includes('--baseline');

/** @type {Array<[string, string, 'app'|'focus'|'public', boolean]>} name, path, 期望壳, 需登录 */
const ROUTES = [
  ['chat', '/chat', 'app', true],
  ['chat-session', '/chat/sess-md-1', 'app', true],
  ['project', '/chat/p/ws-materials', 'app', true],
  ['settings', '/settings', 'app', true],
  ['usage', '/settings/usage', 'app', true],
  ['help', '/help', 'app', true],
  ['release', '/help/release-notes', 'app', true],
  ['share', '/dashboard/ws-materials/share', 'app', true],
  ['paywall', '/upgrade/paywall', 'focus', true],
  ['pricing-auth', '/pricing', 'focus', true],
  ['landing', '/', 'public', false],
  ['login', '/login', 'public', false],
  ['register', '/register', 'public', false],
  ['faq', '/help/faq', 'public', false],
  ['mcp', '/integrations/mcp', 'public', false],
  ['legal', '/legal', 'public', false],
  ['desktop', '/desktop', 'public', false],
  ['pricing-anon', '/pricing', 'public', false],
  ['shared-kb', '/shared/kb/tok-valid-123', 'public', false],
  ['404', '/does-not-exist', 'public', false],
];
const MOBILE = ['chat', 'project', 'settings', 'pricing-auth', 'share', 'landing', 'login', 'shared-kb'];

/** 应用内界面禁止出现的词（受控词表黑名单；B1 收口前仅告警）。 */
const BANNED_TERMS = ['工作区', '知识库', '资料库', '持久资料库', '工作台', '会员', 'Context-OS', '承接'];

const metricsScript = `(() => {
  const vis = (el) => { const r = el.getBoundingClientRect(); const s = getComputedStyle(el); return r.width > 0 && r.height > 0 && s.visibility !== 'hidden' && s.display !== 'none'; };
  const all = [...document.querySelectorAll('body *')].filter(vis);
  const fontSizes = {}; const weights = new Set();
  for (const el of all) {
    const s = getComputedStyle(el);
    if ([...el.childNodes].some(n => n.nodeType === 3 && n.textContent.trim())) {
      fontSizes[s.fontSize] = (fontSizes[s.fontSize] || 0) + 1; weights.add(s.fontWeight);
    }
  }
  const interactive = [...document.querySelectorAll('a[href],button,input,select,textarea,[role=button],[tabindex]')].filter(vis);
  const unnamed = interactive.filter(el => {
    const name = (el.getAttribute('aria-label') || el.getAttribute('title') || el.textContent || el.getAttribute('placeholder') || '').trim();
    const labelled = el.id && document.querySelector('label[for="' + el.id + '"]');
    return !name && !labelled && !el.getAttribute('aria-labelledby');
  }).map(el => el.outerHTML.slice(0, 120));
  const small = interactive.filter(el => { const r = el.getBoundingClientRect(); return r.height < 24 || r.width < 24; })
    .map(el => el.tagName + ':' + Math.round(el.getBoundingClientRect().width) + 'x' + Math.round(el.getBoundingClientRect().height) + ':' + ((el.textContent || el.getAttribute('aria-label') || '').trim().slice(0, 20)));
  const banned = ${JSON.stringify(BANNED_TERMS)}.flatMap(t => {
    const n = (document.body.innerText || '').split(t).length - 1;
    return n > 0 ? [t + '×' + n] : [];
  });
  return {
    title: document.title,
    h1: document.querySelectorAll('h1').length,
    nav: document.querySelectorAll('nav').length,
    main: document.querySelectorAll('main').length,
    fontSizes, weights: [...weights],
    interactive: interactive.length,
    unnamed: unnamed.slice(0, 8), unnamedCount: unnamed.length,
    smallTargets: small.slice(0, 10), smallCount: small.length,
    banned,
    docWidth: document.documentElement.scrollWidth, vw: innerWidth,
  };
})()`;

function check(name, shell, vp, m, errors) {
  const v = [];
  const tags = Object.keys(m.fontSizes);
  const fractional = tags.filter(s => !s.endsWith('.0px') && /\\.[1-9]\\d*px$/.test(s));
  if (m.h1 !== 1) v.push(`h1=${m.h1}（应为 1）`);
  if (tags.length > 7) v.push(`字号 ${tags.length} 种（应 ≤7）: ${tags.join(',')}`);
  if (fractional.length) v.push(`小数字号: ${fractional.join(',')}`);
  const badWeights = m.weights.filter(w => !['400', '500'].includes(w));
  if (badWeights.length) v.push(`字重: ${badWeights.join(',')}`);
  if (shell === 'app' && m.nav < 1) v.push('应用页缺 nav 地标');
  if (m.unnamedCount > 0) v.push(`无可访问名称元素 ×${m.unnamedCount}`);
  if (m.smallCount > 0) v.push(`触控目标<24px ×${m.smallCount}`);
  if (m.docWidth > m.vw) v.push(`横向溢出 ${m.docWidth}>${m.vw}`);
  if (!m.title.includes('Context OS')) v.push(`标题缺品牌: "${m.title}"`);
  if (errors.length) v.push(`页面错误: ${errors[0]}`);
  if (m.banned.length) v.push(`禁用词(告警): ${m.banned.join(' ')}`);
  return v;
}

const routes = routeFilter.length ? ROUTES.filter(r => routeFilter.includes(r[0])) : ROUTES;
const browser = await chromium.launch();
mkdirSync(OUT, { recursive: true });
const report = {};
const titles = {};

async function visit(list, withAuth, vp, tag) {
  const ctx = await browser.newContext({ viewport: vp });
  await ctx.addInitScript(({ base, withAuth }) => {
    window.__POC_CHAT_API_BASE__ = base;
    if (withAuth) {
      const p = { token: 'poc-test-token', user: { id: 'fixture-user', email: 'poc@example.com', full_name: 'PoC' } };
      localStorage.setItem('avrag.auth.v1', JSON.stringify(p));
      document.cookie = 'avrag.auth.session=1; Path=/';
      document.cookie = `avrag.auth.persisted=${encodeURIComponent(JSON.stringify(p))}; Path=/`;
    }
  }, { base: FIX, withAuth });
  for (const [name, path, shell] of list) {
    const page = await ctx.newPage();
    const errors = [];
    page.on('pageerror', e => errors.push(e.message.slice(0, 160)));
    page.on('console', msg => { const t = msg.text(); if (msg.type() === 'error' && !/favicon/.test(t)) errors.push(t.slice(0, 160)); });
    try {
      await page.goto(WEB + path, { waitUntil: 'networkidle', timeout: 30000 });
      await page.waitForTimeout(600);
      const finalPath = new URL(page.url()).pathname;
      const m = await page.evaluate(metricsScript);
      await page.screenshot({ path: join(OUT, `${tag}-${name}.png`) });
      // 按最终落地路径归组标题：同一路由的桌面/移动采样不互斥；
      // 客户端重定向（如匿名 / → /login）收敛到同一最终页也不算重复。
      const titleKey = finalPath;
      if (!titles[m.title]) titles[m.title] = {};
      (titles[m.title][titleKey] ||= []).push(`${tag}-${name}`);
      // 文档自身的 404 是 404 页的预期响应，不是页面错误
      const pageErrors = errors.filter(e => !(path === '/does-not-exist' && /404/.test(e)));
      errors.length = 0; errors.push(...pageErrors);
      report[`${tag}-${name}`] = { path, ...m, errors, violations: check(name, shell, tag, m, errors) };
    } catch (e) {
      report[`${tag}-${name}`] = { path, violations: [`加载失败: ${String(e).slice(0, 160)}`] };
    }
    await page.close();
  }
  await ctx.close();
}

await visit(routes.filter(r => r[3]), true, { width: 1440, height: 900 }, 'd');
await visit(routes.filter(r => !r[3]), false, { width: 1440, height: 900 }, 'd');
await visit(routes.filter(r => r[3] && MOBILE.includes(r[0])), true, { width: 390, height: 844 }, 'm');
await visit(routes.filter(r => !r[3] && MOBILE.includes(r[0])), false, { width: 390, height: 844 }, 'm');
await browser.close();

for (const [title, byPath] of Object.entries(titles)) {
  const paths = Object.keys(byPath);
  if (paths.length > 1) {
    for (const p of paths) for (const sample of byPath[p]) {
      const others = paths.filter(x => x !== p);
      report[sample].violations.push(`标题重复: "${title}" 也用于路径 ${others.join(', ')}`);
    }
  }
}
if (writeBaseline) writeFileSync(join(OUT, 'report.json'), JSON.stringify(report, null, 1));

let hard = 0, warn = 0;
for (const [k, r] of Object.entries(report)) {
  const hardV = r.violations.filter(x => !x.startsWith('禁用词'));
  const warnV = r.violations.filter(x => x.startsWith('禁用词'));
  hard += hardV.length; warn += warnV.length;
  if (r.violations.length) console.log(`\n${k} (${r.path || ''})`);
  hardV.forEach(x => console.log(`  ✗ ${x}`));
  warnV.forEach(x => console.log(`  ⚠ ${x}`));
}
console.log(`\n${Object.keys(report).length} 页 · 违规 ${hard} · 告警 ${warn}`);
process.exit(hard > 0 && !noFail ? 1 : 0);
