import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';

async function analyze(page: Page) {
  return new AxeBuilder({ page }).analyze();
}

function summarize(violations: Awaited<ReturnType<typeof analyze>>['violations']): string {
  return violations
    .map((v) => `${v.impact ?? 'unknown'} ${v.id} x${v.nodes.length}`)
    .join('; ');
}

test.describe('accessibility audit (axe)', () => {
  test('mock panel has no axe violations', async ({ page }) => {
    await page.goto('/?mock=1');
    await page.waitForFunction(() =>
      Boolean((window as Window & { __statusPanel?: unknown }).__statusPanel),
    );
    await page.getByTestId('integration-dolphin-install').waitFor();
    const results = await analyze(page);
    expect(
      results.violations,
      `violations: ${summarize(results.violations) || 'none'}`,
    ).toEqual([]);
  });

  test('design-system route has no axe violations', async ({ page }) => {
    await page.goto('/design-system');
    await page.getByRole('heading').first().waitFor();
    const results = await analyze(page);
    expect(
      results.violations,
      `violations: ${summarize(results.violations) || 'none'}`,
    ).toEqual([]);
  });
});
