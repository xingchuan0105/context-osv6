import { test, expect } from '@playwright/test';
import { seedNextAuth } from './auth-seed';
const fixture = `http://127.0.0.1:${Number(process.env.POC_FIXTURE_PORT || 3201)}`;
test.beforeEach(async ({ page, request }) => {
  await request.post(`${fixture}/admin/reset`);
  await seedNextAuth(page, 'poc-test-token');
  await page.addInitScript(base => { (window as any).__POC_CHAT_API_BASE__ = base; }, fixture);
});
test('dbg rail align', async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 720 });
  await page.goto('/chat/p/ws-materials', { waitUntil: 'networkidle' });
  await expect(page.locator('html')).toHaveAttribute('data-hydrated', '1');
  await page.waitForTimeout(800);
  const out = await page.evaluate(() => {
    const t = (el: Element | null | undefined) => { if (!el) return null; const b = el.getBoundingClientRect(); return { x: Math.round(b.x*10)/10 }; };
    const proj = document.querySelector('[data-testid="project-item"]');
    const headToggle = document.querySelector('[data-testid="projects-section-toggle"]');
    const headSpan = headToggle?.querySelector('span');
    const chatsToggle = document.querySelector('[data-testid="chats-section-toggle"]');
    return {
      headToggle: t(headToggle), headSpan: t(headSpan),
      headSpanText: headSpan?.textContent,
      chatsToggle: t(chatsToggle),
      nameText: t(proj?.querySelector('.rail-project-name')),
      sessTitle: t(proj?.querySelector('.rail-session-title')),
      newChat: t(document.querySelector('[data-testid="new-chat-button"]')),
      chevron: t(proj?.querySelector('[data-testid="project-expand"]')),
    };
  });
  console.log('GEO=' + JSON.stringify(out));
});
