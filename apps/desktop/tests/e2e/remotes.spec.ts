import { expect, test, type Page } from '@playwright/test';

type RemoteLifecycle = 'Invalid' | 'Connected' | 'Disconnected';

interface RemoteLifecycleEntry {
  name: string;
  lifecycle: RemoteLifecycle;
}

interface RemotesPanelMock {
  setRemotes(remotes: RemoteLifecycleEntry[]): void;
  setDelay(ms: number): void;
  setRemoveFailure(message: string | null): void;
  refresh(): Promise<void>;
  remove(name: string): Promise<void>;
}

async function applyRemotes(page: Page, entries: RemoteLifecycleEntry[]): Promise<void> {
  await page.evaluate(async (next: RemoteLifecycleEntry[]) => {
    const panel = (window as Window & { __remotesPanel?: RemotesPanelMock }).__remotesPanel;
    if (!panel) return;
    panel.setRemotes(next);
    await panel.refresh();
  }, entries);
}

async function openMockPanel(page: Page): Promise<void> {
  await page.goto('/?mock=1');
  await page.waitForFunction(() =>
    Boolean((window as Window & { __remotesPanel?: unknown }).__remotesPanel),
  );
}

test.describe('remotes panel (mock client)', () => {
  test('renders lifecycle badges and updates them without a reload', async ({ page }) => {
    await openMockPanel(page);
    await applyRemotes(page, [
      { name: 'alpha', lifecycle: 'Connected' },
      { name: 's3', lifecycle: 'Disconnected' },
    ]);

    const panel = page.getByTestId('remotes-panel');
    const badges = panel.getByTestId('remote-lifecycle');
    await expect(badges).toHaveCount(2, { timeout: 5000 });

    await expect(badges.nth(0)).toHaveText('conectado');
    await expect(badges.nth(0)).toHaveAttribute('data-lifecycle', 'Connected');
    await expect(badges.nth(0)).toHaveAttribute('data-tone', 'success');

    await expect(badges.nth(1)).toHaveText('desconectado');
    await expect(badges.nth(1)).toHaveAttribute('data-lifecycle', 'Disconnected');
    await expect(badges.nth(1)).toHaveAttribute('data-tone', 'warning');

    await applyRemotes(page, [
      { name: 'alpha', lifecycle: 'Invalid' },
      { name: 's3', lifecycle: 'Disconnected' },
    ]);

    await expect(badges.nth(0)).toHaveText('inválido');
    await expect(badges.nth(0)).toHaveAttribute('data-lifecycle', 'Invalid');
    await expect(badges.nth(0)).toHaveAttribute('data-tone', 'danger');
    await expect(panel).toContainText('alpha');
    await expect(panel).toContainText('s3');
  });

  test('loads configured remotes without a manual refresh', async ({ page }) => {
    await openMockPanel(page);
    await page.evaluate(() => {
      const panel = (window as Window & { __remotesPanel?: RemotesPanelMock }).__remotesPanel;
      panel?.setRemotes([{ name: 'auto', lifecycle: 'Connected' }]);
    });

    await expect(page.getByTestId('remote-lifecycle')).toHaveText('conectado', {
      timeout: 7000,
    });
  });

  test('removes a remote after confirming the dialog', async ({ page }) => {
    await openMockPanel(page);
    await applyRemotes(page, [
      { name: 'alpha', lifecycle: 'Connected' },
      { name: 's3', lifecycle: 'Disconnected' },
    ]);

    const panel = page.getByTestId('remotes-panel');
    await expect(panel.getByTestId('remote-item')).toHaveCount(2, { timeout: 5000 });

    page.on('dialog', (dialog) => dialog.accept());
    await page.getByTestId('remote-remove').first().click();

    await expect(panel.getByTestId('remote-item')).toHaveCount(1);
    await expect(panel).not.toContainText('alpha');
    await expect(panel).toContainText('s3');
  });

  test('keeps the remote and surfaces the error when removal fails', async ({ page }) => {
    await openMockPanel(page);
    await applyRemotes(page, [{ name: 'alpha', lifecycle: 'Connected' }]);

    const panel = page.getByTestId('remotes-panel');
    await expect(panel.getByTestId('remote-item')).toHaveCount(1, { timeout: 5000 });

    await page.evaluate(() => {
      const panel = (window as Window & { __remotesPanel?: RemotesPanelMock }).__remotesPanel;
      panel?.setDelay(5000);
      panel?.setRemoveFailure('falha ao remover');
    });

    page.on('dialog', (dialog) => dialog.accept());
    await page.getByTestId('remote-remove').first().click();

    await expect(panel.getByTestId('remotes-error')).toHaveText('falha ao remover');
    await expect(panel.getByTestId('remote-item')).toHaveCount(1);
    await expect(panel).toContainText('alpha');
  });
});
