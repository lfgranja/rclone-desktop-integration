import { expect, test, type Page } from '@playwright/test';

interface OverlaySupport {
  available: boolean;
  badge: boolean;
  percentage: boolean;
}

interface OverlayPanelMock {
  setSupport(support: OverlaySupport): void;
  refresh(): Promise<void>;
}

async function openMockPanel(page: Page): Promise<void> {
  await page.goto('/?mock=1');
  await page.waitForFunction(() =>
    Boolean((window as Window & { __overlayPanel?: unknown }).__overlayPanel),
  );
}

test.describe('overlay notice (mock client)', () => {
  test('warns about missing overlays without hiding the rest of the panel', async ({ page }) => {
    await openMockPanel(page);

    const notice = page.getByTestId('overlay-unavailable');
    await expect(notice).toBeVisible({ timeout: 5000 });
    await expect(notice).toHaveAttribute('role', 'status');
    await expect(notice).toContainText('Emblemas do sistema');
    await expect(notice).toContainText(
      'Nenhum adaptador de gerenciador de arquivos está disponível nesta instalação.',
    );
    await expect(page.getByTestId('status-panel')).toBeVisible();
    await expect(page.getByTestId('remotes-panel')).toBeVisible();
  });

  test('removes the notice once overlay support is available', async ({ page }) => {
    await openMockPanel(page);
    await expect(page.getByTestId('overlay-unavailable')).toBeVisible({ timeout: 5000 });

    await page.evaluate(async () => {
      const panel = (window as Window & { __overlayPanel?: OverlayPanelMock }).__overlayPanel;
      if (!panel) return;
      panel.setSupport({ available: true, badge: true, percentage: false });
      await panel.refresh();
    });

    await expect(page.getByTestId('overlay-unavailable')).toHaveCount(0, { timeout: 5000 });
    await expect(page.getByTestId('status-panel')).toBeVisible();
    await expect(page.getByTestId('remotes-panel')).toBeVisible();
  });
});
