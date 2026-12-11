import { expect, test, type Page } from '@playwright/test';

interface OverlayHostAvailability {
  host: string;
  name: string;
  availability: string;
  reason?: string;
}

interface OverlayAvailabilityPanelMock {
  setHosts(hosts: OverlayHostAvailability[]): void;
  setFailure(message: string | null): void;
  refresh(): Promise<void>;
}

async function openMockPanel(page: Page): Promise<void> {
  await page.goto('/?mock=1');
  await page.waitForFunction(() =>
    Boolean((window as Window & { __overlayAvailabilityPanel?: unknown }).__overlayAvailabilityPanel),
  );
}

async function applyHosts(page: Page, hosts: OverlayHostAvailability[]): Promise<void> {
  await page.evaluate(async (next: OverlayHostAvailability[]) => {
    const panel = (window as Window & { __overlayAvailabilityPanel?: OverlayAvailabilityPanelMock })
      .__overlayAvailabilityPanel;
    if (!panel) return;
    panel.setHosts(next);
    await panel.refresh();
  }, hosts);
}

test.describe('overlay host availability (mock client)', () => {
  test('lists detected managers with their reason and hides absent ones', async ({ page }) => {
    await openMockPanel(page);
    await applyHosts(page, [
      { host: 'dolphin', name: 'Dolphin (KDE)', availability: 'available' },
      {
        host: 'nautilus',
        name: 'Nautilus (GNOME Files)',
        availability: 'needs-host-package',
        reason: 'install python3-nautilus (nautilus-python)',
      },
      { host: 'thunar', name: 'Thunar (Xfce)', availability: 'not-installed' },
    ]);

    await expect(page.getByTestId('overlay-host')).toHaveCount(2);
    await expect(page.locator('[data-host="nautilus"]')).toHaveAttribute(
      'data-availability',
      'needs-host-package',
    );
    await expect(page.locator('[data-host="nautilus"]')).toContainText(
      'install python3-nautilus (nautilus-python)',
    );
    await expect(page.locator('[data-host="thunar"]')).toHaveCount(0);
    await expect(page.getByTestId('overlay-hosts-actions-note')).toContainText(
      'Atualizar listagem',
    );
    await expect(page.getByTestId('overlay-hosts-actions-note')).toContainText(
      'Copiar link público',
    );
    await page.screenshot({ path: 'test-results/overlay-hosts.png' });
  });

  test('shows the empty state and a failed read as an alert', async ({ page }) => {
    await openMockPanel(page);
    await applyHosts(page, []);
    await expect(page.getByTestId('overlay-hosts-empty')).toBeVisible();

    await page.evaluate(async () => {
      const panel = (window as Window & { __overlayAvailabilityPanel?: OverlayAvailabilityPanelMock })
        .__overlayAvailabilityPanel;
      if (!panel) return;
      panel.setFailure('bridge offline');
      await panel.refresh();
    });
    await expect(page.getByRole('alert')).toContainText('bridge offline');

    await page.evaluate(async () => {
      const panel = (window as Window & { __overlayAvailabilityPanel?: OverlayAvailabilityPanelMock })
        .__overlayAvailabilityPanel;
      if (!panel) return;
      panel.setHosts([]);
      panel.setFailure(null);
    });
    await page.getByTestId('overlay-hosts-retry').click();
    await expect(page.getByTestId('overlay-hosts-empty')).toBeVisible();
  });
});
