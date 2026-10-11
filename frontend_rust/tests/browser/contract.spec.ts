import { test, expect } from '@playwright/test';
import { readdirSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

// 契约一致性：fixture 响应 vs 真实后端录制的 golden 形状比对。
// 消费者驱动契约的轻量落地：golden 由 tools/record-golden.mjs 从 LIVE_API_BASE
// 录制（键集合+JSON 类型即契约），此处校验 fixture 至少覆盖 golden 的每个字段。
// golden 为 null 的字段只校验存在性（无法从 null 推断类型）；fixture 允许多余字段。
// 后端改契约时重跑录制脚本刷新 golden；fixture 改形状无需动本文件。

const FIXTURE_BASE = `http://127.0.0.1:${Number(process.env.POC_FIXTURE_PORT || 3201)}`;
const goldenDir = join(dirname(fileURLToPath(import.meta.url)), '..', 'fixtures', 'golden');

type Golden = { endpoint: string; fixturePath: string; body: unknown };

function shapeDiff(expected: unknown, actual: unknown, path: string): string[] {
  if (expected === null) {
    return actual === undefined ? [`missing key: ${path}`] : [];
  }
  if (Array.isArray(expected)) {
    if (!Array.isArray(actual)) return [`${path}: golden array vs fixture ${typeof actual}`];
    if (expected.length === 0 || actual.length === 0) return [];
    return actual.flatMap((item, i) => shapeDiff(expected[0], item, `${path}[${i}]`));
  }
  if (typeof expected === 'object') {
    if (typeof actual !== 'object' || actual === null || Array.isArray(actual)) {
      return [`${path}: golden object vs fixture ${Array.isArray(actual) ? 'array' : typeof actual}`];
    }
    const a = actual as Record<string, unknown>;
    const e = expected as Record<string, unknown>;
    return Object.keys(e).flatMap((key) =>
      shapeDiff(e[key], a[key], path ? `${path}.${key}` : key),
    );
  }
  return typeof actual !== typeof expected
    ? [`${path}: golden ${typeof expected} vs fixture ${typeof actual}`]
    : [];
}

const goldens = readdirSync(goldenDir)
  .filter((name) => name.endsWith('.json'))
  .map((name) => ({ name: name.replace(/\.json$/, ''), file: join(goldenDir, name) }));

test.describe('fixture ↔ backend contract', () => {
  test.skip(goldens.length === 0, 'no goldens recorded — run tools/record-golden.mjs');

  for (const { name, file } of goldens) {
    test(`${name} fixture response covers golden shape`, async ({ request }) => {
      const golden = JSON.parse(readFileSync(file, 'utf8')) as Golden;
      const res = await request.get(`${FIXTURE_BASE}${golden.fixturePath}`, {
        headers: { Authorization: 'Bearer poc-test-token' },
      });
      expect(res.status(), `${name}: ${golden.fixturePath}`).toBe(200);
      const body = await res.json();
      const diffs = shapeDiff(golden.body, body, '');
      expect(diffs, `${name} shape drift:\n${diffs.join('\n')}`).toEqual([]);
    });
  }
});
