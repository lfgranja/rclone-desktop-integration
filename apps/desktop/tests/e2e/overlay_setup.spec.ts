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

interface OverlaySetupPanelMock {
  setFailure(message: string | null): void;
}

async function openMockPanel(page: Page): Promise<void> {
  await page.goto('/?mock=1');
  await page.waitForFunction(
    () =>
      Boolean((window as Window & { __overlayPanel?: unknown }).__overlayPanel) &&
      Boolean((window as Window & { __overlaySetupPanel?: unknown }).__overlaySetupPanel),
  );
}

test.describe('overlay integration setup (mock client)', () => {
  test('installs and removes the Dolphin integration', async ({ page }) => {
    await openMockPanel(page);
    await expect(page.getByTestId('integration-dolphin-state')).toHaveAttribute(
      'data-state',
      'available',
    );

    await page.getByTestId('integration-dolphin-install').click();
    await expect(page.getByTestId('overlay-setup-message')).toHaveText('7 arquivo(s) instalado(s)');

    // The real disk changed; in mock mode the capability is flipped by hand.
    await page.evaluate(async () => {
      const panel = (window as Window & { __overlayPanel?: OverlayPanelMock }).__overlayPanel;
      if (!panel) return;
      panel.setSupport({ available: true, badge: true, percentage: false });
      await panel.refresh();
    });
    await expect(page.getByTestId('integration-dolphin-state')).toHaveAttribute(
      'data-state',
      'installed',
    );
    await page.screenshot({ path: 'test-results/overlay-setup-installed.png' });

    await page.getByTestId('integration-dolphin-remove').click();
    await expect(page.getByTestId('overlay-setup-message')).toHaveText('7 arquivo(s) removido(s)');
  });

  test('shows a bridge failure as an alert', async ({ page }) => {
    await openMockPanel(page);
    await page.evaluate(() => {
      const panel = (window as Window & { __overlaySetupPanel?: OverlaySetupPanelMock })
        .__overlaySetupPanel;
      panel?.setFailure('unable to install overlay integration');
    });

    await page.getByTestId('integration-dolphin-install').click();

    await expect(page.getByTestId('overlay-setup-error')).toHaveText(
      'unable to install overlay integration',
    );
    await expect(page.getByTestId('overlay-setup-error')).toHaveAttribute('role', 'alert');
  });
});
