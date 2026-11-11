import { test, expect, type Page } from '@playwright/test';
import { seedNextAuth } from './auth-seed';

const FIXTURE_BASE = `http://127.0.0.1:${Number(process.env.POC_FIXTURE_PORT || 3201)}`;

function collectPageErrors(page: Page, allow: RegExp[] = []) {
  const errors: string[] = [];
  page.on('pageerror', (error) => errors.push(`pageerror: ${error.message}`));
  page.on('console', (message) => {
    if (message.type() !== 'error') return;
    const text = message.text();
    if (/favicon/.test(text)) return;
    if (allow.some((pattern) => pattern.test(text))) return;
    errors.push(`console.error: ${text}`);
  });
  return errors;
}

test.describe('首页产品根（E4.3）', () => {
  test.use({ javaScriptEnabled: false });

  test('无 JS 时 SSR 输出产品价值主张、CTA 与结构化数据', async ({ page }) => {
    const errors = collectPageErrors(page);
    await page.goto('/', { waitUntil: 'domcontentloaded' });

    await expect(page.getByTestId('home-page')).toBeVisible();
    await expect(page.getByRole('heading', { level: 1 })).toContainText('一个项目');
    await expect(page.getByRole('heading', { level: 1 })).toContainText('装下你的全部知识工作');
    await expect(page.getByTestId('home-page')).toContainText('全能个人知识库');
    // Evidence Studio：短 H1 负责阅读，完整品类说明与证据链继续承担产品事实。
    await expect(page.getByTestId('home-evidence-chain')).toContainText('引用');
    await expect(page.getByTestId('home-capabilities')).toContainText('三种方式');
    await expect(page.getByTestId('home-primary-cta')).toHaveAttribute(
      'href',
      '/register?next=/chat',
    );
    await expect(page.getByTestId('home-demo-cta')).toHaveAttribute(
      'href',
      '/shared/kb/6a2d1cb1-61a5-48ee-b072-5d71a3ff771f',
    );
    // 证据区是真实问答/原文的文字摘录（旧版截图已随 Cream 主题退场）
    await expect(page.locator('.home-proof-answer .home-proof-excerpt')).toContainText('Ontology');
    await expect(page.locator('.home-proof-source .home-proof-excerpt')).toContainText(
      'wiki__Synthesis__三类 Ontology 视角对照.md',
    );
    await expect(page.locator('.home-corpus-band')).toContainText('285');
    await expect(
      page.getByTestId('home-page').getByRole('link', { name: '进入应用' }),
    ).toHaveAttribute('href', '/chat');

    // canonical + hreflang + JSON-LD（SSR HTML 静态可达，无需 JS；script 内容用 textContent 断言）
    const canonical = page.locator('link[rel="canonical"]');
    await expect(canonical).toHaveAttribute('href', '/');
    const jsonLd = page.locator('script[type="application/ld+json"]');
    expect(await jsonLd.count()).toBeGreaterThanOrEqual(3);
    const firstLd = await jsonLd.first().evaluate((el) => el.textContent ?? '');
    expect(firstLd).toContain('ContextLM');
    const lastLd = await jsonLd.last().evaluate((el) => el.textContent ?? '');
    expect(lastLd).toContain('SoftwareApplication');

    expect(errors).toEqual([]);
  });

  test('320/375 无横向溢出，营销 CTA 保持单行与触达尺寸', async ({ page }) => {
    for (const width of [320, 375]) {
      await page.setViewportSize({ width, height: 800 });
      await page.goto('/', { waitUntil: 'domcontentloaded' });
      // 图片与 @import 字体/样式加载完成前，SSR 首帧可能短暂出现自然宽度。
      // 等最终布局稳定后再测溢出，不断言与截图同步方式保持不变。
      await page.waitForLoadState('load');

      expect(
        await page.evaluate(() => document.documentElement.scrollWidth - innerWidth),
      ).toBeLessThanOrEqual(1);
      await expect(page.locator('.home-hero-title span')).toHaveCount(2);
      for (const testId of ['home-primary-cta', 'home-demo-cta']) {
        const cta = page.getByTestId(testId);
        await expect(cta).toBeVisible();
        await expect(cta).toHaveCSS('white-space', 'nowrap');
        const box = await cta.boundingBox();
        expect(box!.height).toBeGreaterThanOrEqual(44);
        expect(box!.height).toBeLessThanOrEqual(52);
        expect(
          await cta.evaluate((el) => el.scrollWidth - el.clientWidth),
        ).toBeLessThanOrEqual(1);
      }
    }
  });

  test('1280×800 首屏可见标题、品类说明、主 CTA 与校样', async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto('/', { waitUntil: 'domcontentloaded' });

    await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
    await expect(page.locator('.home-hero-subtitle')).toBeVisible();
    await expect(page.locator('.home-proof-answer')).toBeVisible();
    const ctaBox = await page.getByTestId('home-primary-cta').boundingBox();
    expect(ctaBox!.y + ctaBox!.height).toBeLessThanOrEqual(800);
  });
});

test.describe('首页入口路由（E4.3）', () => {
  test('未登录访问 / 呈现公开产品首页', async ({ page }) => {
    const errors = collectPageErrors(page);
    await page.goto('/', { waitUntil: 'domcontentloaded' });
    await expect(page.getByTestId('home-page')).toBeVisible({ timeout: 15_000 });
    await expect(page.getByTestId('mkt-nav-enter-app')).toHaveAttribute('href', '/chat');
    expect(errors).toEqual([]);
  });

  test('已登录会话访问 / 跳转 /chat', async ({ page }) => {
    const errors = collectPageErrors(page);
    await seedNextAuth(page, 'poc-test-token');
    await page.addInitScript((base) => {
      (window as unknown as { __POC_CHAT_API_BASE__: string }).__POC_CHAT_API_BASE__ = base;
    }, FIXTURE_BASE);
    await page.goto('/', { waitUntil: 'domcontentloaded' });
    await expect(page).toHaveURL(/\/chat$/, { timeout: 15_000 });
    expect(errors).toEqual([]);
  });
});

test.describe('抓取协议与站长验证（E4.3）', () => {
  test('/llms.txt 输出 agent 可读站点索引', async ({ request }) => {
    const response = await request.get('/llms.txt');
    expect(response.status()).toBe(200);
    expect(response.headers()['content-type']).toContain('text/plain');
    const body = await response.text();
    expect(body).toContain('# Context OS by ContextLM');
    expect(body).toContain('https://app.contextlm.top/help/api-access/agents');
    expect(body).toContain('https://app.contextlm.top/integrations/mcp');
  });

  test('百度站长文件验证返回指定位串', async ({ request }) => {
    const response = await request.get('/baidu_verify_codeva-THd6TRYMwv.html');
    expect(response.status()).toBe(200);
    expect(await response.text()).toBe('c3054d0735912577ce4407383c2a7965');
  });

  test('FAQ 页挂载 FAQPage 结构化数据', async ({ page }) => {
    const errors = collectPageErrors(page);
    await page.goto('/help/faq', { waitUntil: 'domcontentloaded' });
    const ldTexts = await page
      .locator('script[type="application/ld+json"]')
      .evaluateAll((scripts) => scripts.map((s) => s.textContent ?? ''));
    const faqLd = ldTexts.find((text) => text.includes('FAQPage'));
    expect(faqLd).toBeTruthy();
    expect(faqLd).toContain('Context OS 是什么？');
    expect(errors).toEqual([]);
  });
});
