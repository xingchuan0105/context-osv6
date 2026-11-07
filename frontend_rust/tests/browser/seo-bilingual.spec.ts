import { test, expect } from '@playwright/test';

/**
 * B2 技术 SEO 回归：双语回链、标题 locale、索引页描述、分享页 noindex。
 * 这些断言都只读 SSR 头部，不需要 JS，也不依赖登录态。
 */

const BILINGUAL_FAMILIES = ['/integrations', '/compare', '/scenarios', '/help/release-notes'];

function altLinks(html: string): string[] {
  return [...html.matchAll(/hreflang="([a-zA-Z-]+)"/g)].map((m) => m[1]);
}

test.describe('双语回链', () => {
  test('首页中英双向声明 alternate', async ({ request }) => {
    for (const path of ['/', '/en']) {
      const response = await request.get(path);
      const html = await response.text();
      expect(altLinks(html), path).toEqual(
        expect.arrayContaining(['zh-CN', 'en', 'x-default']),
      );
    }
  });

  for (const family of BILINGUAL_FAMILIES) {
    test(`组件型页面 ${family} 与 /en 镜像互指`, async ({ request }) => {
      const zh = await (await request.get(family)).text();
      const en = await (await request.get(`/en${family}`)).text();
      for (const [label, html] of [
        [family, zh],
        [`/en${family}`, en],
      ] as const) {
        const langs = altLinks(html);
        expect(langs, label).toEqual(expect.arrayContaining(['zh-CN', 'en', 'x-default']));
        expect(langs, label).toContain('en');
      }
      // 反向验证：中文源声明英文镜像，英文页声明中文 canonical。
      expect(zh).toContain(`href="/en${family}"`);
      expect(en).toContain(`href="${family}"`);
    });
  }
});

test.describe('标题与描述', () => {
  test('/en/pricing 使用英文标题，/pricing 使用中文标题', async ({ request }) => {
    const en = await (await request.get('/en/pricing')).text();
    const zh = await (await request.get('/pricing')).text();
    expect(en).toContain('<title>Pricing · Context OS</title>');
    expect(zh).toContain('<title>套餐定价 · Context OS</title>');
  });

  test('定价页两语都有 description，第三方声明页只有一个 H1', async ({ request }) => {
    for (const path of ['/pricing', '/en/pricing']) {
      const html = await (await request.get(path)).text();
      const match = html.match(/<meta name="description" content="([^"]+)"/);
      expect(match?.[1]?.length ?? 0, path).toBeGreaterThan(20);
      expect((html.match(/<meta name="description"/g) ?? []).length, path).toBe(1);
    }
    for (const path of ['/legal/licenses/third-party', '/en/legal/licenses/third-party']) {
      const html = await (await request.get(path)).text();
      expect((html.match(/<h1[\s>]/g) ?? []).length, path).toBe(1);
    }
  });

  test('索引页输出 description', async ({ request }) => {
    for (const path of ['/integrations', '/compare', '/scenarios', '/help/release-notes']) {
      const html = await (await request.get(path)).text();
      const match = html.match(/<meta name="description" content="([^"]+)"/);
      expect(match?.[1]?.length ?? 0, path).toBeGreaterThan(10);
    }
  });
});

test.describe('分享页索引策略', () => {
  test('公开知识库分享页 noindex, follow', async ({ request }) => {
    const html = await (
      await request.get('/shared/kb/6a2d1cb1-61a5-48ee-b072-5d71a3ff771f')
    ).text();
    expect(html).toContain('<meta name="robots" content="noindex, follow"');
  });
});
