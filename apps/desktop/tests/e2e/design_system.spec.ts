import { expect, test, type Page } from '@playwright/test';

interface PanelStatus {
  path: string;
  state: string;
  percentage?: number;
  stale?: boolean;
  generation: number;
}

interface StatusPanelMock {
  setStatuses(statuses: PanelStatus[]): void;
  refresh(): Promise<void>;
}

async function openMockPanel(page: Page): Promise<void> {
  await page.goto('/?mock=1');
  await page.waitForFunction(() => Boolean((window as Window & { __statusPanel?: unknown }).__statusPanel));
}

async function seed(page: Page): Promise<void> {
  await page.evaluate(async () => {
    const panel = (window as Window & { __statusPanel?: StatusPanelMock }).__statusPanel;
    if (!panel) throw new Error('mock panel missing');
    panel.setStatuses([
      { path: '/mnt/rclone/demo/upload.jpg', state: 'Uploading', percentage: 45, generation: 4 },
      { path: '/mnt/rclone/demo/pending.jpg', state: 'PendingUpload', generation: 3 },
      { path: '/mnt/rclone/demo/error.log', state: 'Error', generation: 2 },
      { path: '/mnt/rclone/demo/local.pdf', state: 'LocalAvailable', generation: 1 },
    ]);
    await panel.refresh();
  });
}

test.describe('design system behaviour', () => {
  test('filters rows without leaving the canonical state vocabulary', async ({ page }) => {
    await openMockPanel(page);
    await seed(page);

    await expect(page.getByTestId('status-list').locator('[data-testid="status-tile"]')).toHaveCount(4);
    await page.getByTestId('filter-errors').click();
    await expect(page.getByTestId('status-list').locator('[data-testid="status-tile"]')).toHaveCount(1);
    await expect(page.getByText('/mnt/rclone/demo/error.log')).toBeVisible();
    await expect(page.getByText('/mnt/rclone/demo/upload.jpg')).toHaveCount(0);

    await page.getByTestId('filter-all').click();
    await expect(page.getByTestId('status-list').locator('[data-testid="status-tile"]')).toHaveCount(4);
  });

  test('theme toggle switches the document theme and persists for the session', async ({ page }) => {
    await openMockPanel(page);
    const toggle = page.getByTestId('theme-toggle');

    await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');
    await toggle.click();
    await expect(page.locator('html')).toHaveAttribute('data-theme', 'light');
    await page.reload();
    await expect(page.locator('html')).toHaveAttribute('data-theme', 'light');
    // Wait for hydration/onMount: the pre-paint script sets the attribute
    // before Svelte attaches the click handler.
    await expect(toggle).toHaveAttribute('aria-label', 'Ativar tema escuro');
    await toggle.click();
    await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');
  });

  test('living design system route renders states and tokens', async ({ page }) => {
    await page.goto('/design-system');

    await expect(page.getByRole('heading', { name: 'Design System', level: 1 })).toBeVisible();
    await expect(page.getByRole('heading', { name: 'Dez estados canônicos' })).toBeVisible();
    await expect(page.getByText('CacheRestarting')).toBeVisible();
    await expect(page.getByText('--ds-color-brand')).toBeVisible();
  });

  test('living guide exposes a working skip link', async ({ page }) => {
    await page.goto('/design-system');
    await page.keyboard.press('Tab');

    const skip = page.getByRole('link', { name: 'Pular para o conteúdo' });
    await expect(skip).toBeFocused();
    await expect(skip).toBeVisible();
    await skip.press('Enter');
    await expect(page.locator('#guide-main')).toBeFocused();
  });

  test('shows stale observations only under the Obsoletos filter', async ({ page }) => {
    await openMockPanel(page);
    await page.evaluate(async () => {
      const panel = (window as Window & { __statusPanel?: StatusPanelMock }).__statusPanel;
      if (!panel) throw new Error('mock panel missing');
      panel.setStatuses([
        { path: '/mnt/rclone/demo/old.bin', state: 'Unavailable', stale: true, generation: 1 },
      ]);
      await panel.refresh();
    });

    await expect(page.getByTestId('status-metric-stale')).toHaveText('1');
    await expect(page.getByTestId('filter-stale')).toContainText('1');
    await page.getByTestId('filter-stale').click();
    await expect(page.getByTestId('status-list').locator('[data-testid="status-tile"]')).toHaveCount(1);
    await expect(page.getByText('/mnt/rclone/demo/old.bin')).toBeVisible();
    await expect(page.getByTestId('status-stale')).toBeVisible();
  });

  test('mobile layout has no horizontal overflow', async ({ page }) => {
    await page.setViewportSize({ width: 320, height: 844 });
    await openMockPanel(page);
    await seed(page);

    const dimensions = await page.evaluate(() => ({
      scrollWidth: document.documentElement.scrollWidth,
      innerWidth: window.innerWidth,
    }));
    expect(dimensions.scrollWidth).toBeLessThanOrEqual(dimensions.innerWidth + 1);
  });

  test('design-system route has no horizontal overflow at 320px', async ({ page }) => {
    await page.setViewportSize({ width: 320, height: 844 });
    await page.goto('/design-system');
    await page.getByRole('heading').first().waitFor();

    const dimensions = await page.evaluate(() => ({
      scrollWidth: document.documentElement.scrollWidth,
      innerWidth: window.innerWidth,
    }));
    expect(dimensions.scrollWidth).toBeLessThanOrEqual(dimensions.innerWidth + 1);
  });
});
