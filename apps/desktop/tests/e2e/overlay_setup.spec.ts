import { expect, test, type Page } from '@playwright/test';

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
    await expect(page.getByTestId('overlay-setup-live')).toHaveText('7 arquivo(s) instalado(s)');

    // Mock parity: the support mock follows the setup mock automatically.
    await expect(page.getByTestId('integration-dolphin-state')).toHaveAttribute(
      'data-state',
      'installed',
    );
    await page.screenshot({ path: 'test-results/overlay-setup-installed.png' });

    await page.getByTestId('integration-dolphin-remove').click();
    await expect(page.getByTestId('overlay-setup-live')).toHaveText('7 arquivo(s) removido(s)');
    await expect(page.getByTestId('integration-dolphin-state')).toHaveAttribute(
      'data-state',
      'available',
    );
  });

  test('installs and removes the Python family separately from Dolphin', async ({ page }) => {
    await openMockPanel(page);
    await expect(page.getByTestId('integration-python-state')).toHaveAttribute(
      'data-state',
      'available',
    );

    await page.getByTestId('integration-python-install').click();
    await expect(page.getByTestId('overlay-python-setup-live')).toHaveText(
      '9 arquivo(s) instalado(s)',
    );
    await expect(page.getByTestId('integration-python-state')).toHaveAttribute(
      'data-state',
      'installed',
    );
    await page.getByTestId('integration-python-remove').click();
    await expect(page.getByTestId('overlay-python-setup-live')).toHaveText(
      '9 arquivo(s) removido(s)',
    );
    await expect(page.getByTestId('integration-python-state')).toHaveAttribute(
      'data-state',
      'available',
    );
  });

  test('skips and reopens the inline list, and shows the empty state', async ({ page }) => {
    await openMockPanel(page);
    await expect(page.getByTestId('overlay-setup-empty')).toBeVisible();

    // A click can be lost while the dev server is hydrating under load; the
    // assertion stays the same, only the action is retried.
    await expect(async () => {
      await page.getByTestId('overlay-setup-skip').click();
      await expect(page.getByTestId('overlay-setup')).toHaveCount(0);
    }).toPass({ timeout: 15_000 });

    // ADR 0006: the dismissal survives a relaunch until explicitly reopened.
    await page.reload();
    await expect(page.getByTestId('overlay-setup')).toHaveCount(0);
    await expect(page.getByTestId('overlay-setup-show')).toBeVisible();

    await expect(async () => {
      await page.getByTestId('overlay-setup-show').click();
      await expect(page.getByTestId('overlay-setup')).toBeVisible();
    }).toPass({ timeout: 15_000 });

    // Reopening must remove the stored key, not only hide the list.
    await page.reload();
    await expect(page.getByTestId('overlay-setup')).toBeVisible();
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
