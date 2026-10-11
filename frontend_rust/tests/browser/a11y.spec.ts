import { test, expect, type Page } from '@playwright/test';
import { AxeBuilder } from '@axe-core/playwright';
import { existsSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import { seedNextAuth } from './auth-seed';

// 无障碍自动扫描（@axe-core/playwright）：对关键页面跑 WCAG 2.1 A/AA 规则集。
// 断言策略：severe 违例按页面对照 fixtures/a11y-known.json 基线——
// 基线内按节点数记账（修复后必须下调，归零即删键）；基线外或超数的违例失败。
// moderate/minor 只打印清单。基线文件即「已知债清单」，不是隐身斗篷。

const FIXTURE_BASE = `http://127.0.0.1:${Number(process.env.POC_FIXTURE_PORT || 3201)}`;

async function gotoAuthed(page: Page, path: string) {
  await seedNextAuth(page, 'poc-test-token');
  await page.addInitScript((base) => {
    (window as unknown as { __POC_CHAT_API_BASE__: string }).__POC_CHAT_API_BASE__ = base;
  }, FIXTURE_BASE);
  await page.goto(path, { waitUntil: 'domcontentloaded' });
  await expect(page.getByTestId('chat-canvas')).toBeVisible();
}

const knownFile = join(
  dirname(fileURLToPath(import.meta.url)),
  '..',
  'fixtures',
  'a11y-known.json',
);
const known: Record<string, Record<string, number>> = existsSync(knownFile)
  ? (JSON.parse(readFileSync(knownFile, 'utf8')) as Record<string, Record<string, number>>)
  : {};

async function scan(page: Page, name: string) {
  const results = await new AxeBuilder({ page })
    .withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa'])
    .analyze();
  const severe = results.violations.filter((v) =>
    ['critical', 'serious'].includes(v.impact ?? ''),
  );
  const minor = results.violations.filter((v) =>
    ['moderate', 'minor'].includes(v.impact ?? ''),
  );
  if (minor.length) {
    console.log(
      `[a11y:${name}] moderate/minor:`,
      minor.map((v) => `${v.id}(${v.nodes.length})`).join(', '),
    );
  }
  const allowance = known[name] ?? {};
  return severe.flatMap((v) => {
    const allowed = allowance[v.id] ?? 0;
    if (v.nodes.length <= allowed) return [];
    const over = v.nodes.length - allowed;
    return [`${v.id}: ${over} node(s) over baseline ${allowed} — ${v.helpUrl}`];
  });
}

test.describe('无障碍扫描', () => {
  test('/ 公开首页无严重违例', async ({ page }) => {
    await page.goto('/', { waitUntil: 'domcontentloaded' });
    expect(await scan(page, 'home')).toEqual([]);
  });

  test('/login 登录页无严重违例', async ({ page }) => {
    await page.goto('/login', { waitUntil: 'domcontentloaded' });
    await expect(page.getByTestId('login-submit')).toBeVisible();
    expect(await scan(page, 'login')).toEqual([]);
  });

  test('/chat 应用壳无严重违例', async ({ page }) => {
    await gotoAuthed(page, '/chat');
    await expect(page.getByTestId('composer-input')).toBeVisible();
    expect(await scan(page, 'chat')).toEqual([]);
  });
});
